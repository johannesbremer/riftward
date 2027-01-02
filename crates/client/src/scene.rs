use crate::{
    models,
    session::Session,
    tiles::{self, Batch, color, team_rgb},
};
use bevy::{
    camera::visibility::{NoFrustumCulling, RenderLayers},
    core_pipeline::tonemapping::Tonemapping,
    light::{CascadeShadowConfigBuilder, NotShadowCaster, PointLightShadowMap, cluster::ClusterConfig},
    prelude::*,
};
use rift_arena::{
    CANNON_GRAVITY, DT, Effect, Item, Team, cannon_launch, construction, placement, targeting,
    world::{Block, Flow, cell, center},
};
use std::collections::BTreeMap;

const DEFAULT_SUN: Vec3 = vec3(-44., 69., 36.);
const CLOUD_SHADER: Handle<Shader> = bevy::asset::uuid_handle!("88791541-f85b-48fc-8053-0c817c61fdfa");
const CLOUD_MATERIAL: Handle<CloudMaterial> =
    bevy::asset::uuid_handle!("1af1fcdb-0c17-4b6c-9369-602f2f25d1f6");

#[derive(Asset, TypePath, bevy::render::render_resource::AsBindGroup, Clone)]
struct CloudMaterial {
    #[uniform(0)]
    sun: Vec4,
}

impl Material for CloudMaterial {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        CLOUD_SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn depth_bias(&self) -> f32 {
        -2000.
    }
}

const BASALT_SHADER: Handle<Shader> = bevy::asset::uuid_handle!("cfa78129-a4bb-4ba3-b891-9328dd17ed92");
const BASALT_MATERIAL: Handle<BasaltMaterial> =
    bevy::asset::uuid_handle!("ae712a6a-a390-42a8-88be-417886ef4c9a");

#[derive(Asset, TypePath, bevy::render::render_resource::AsBindGroup, Clone)]
pub struct BasaltMaterial {
    #[uniform(0)]
    clock: Vec4,
}

impl Material for BasaltMaterial {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        BASALT_SHADER.into()
    }
}

pub fn scenery_plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<BasaltMaterial>::default());
    bevy::asset::load_internal_asset!(app, BASALT_SHADER, "basalt.wgsl", Shader::from_wgsl);
    app.world_mut()
        .resource_mut::<Assets<BasaltMaterial>>()
        .insert(BASALT_MATERIAL.id(), BasaltMaterial { clock: Vec4::ZERO })
        .unwrap();

    app.add_plugins(MaterialPlugin::<CloudMaterial>::default());
    bevy::asset::load_internal_asset!(app, CLOUD_SHADER, "summit_cloud.wgsl", Shader::from_wgsl);
    app.world_mut()
        .resource_mut::<Assets<CloudMaterial>>()
        .insert(CLOUD_MATERIAL.id(), CloudMaterial { sun: models::sky::summit_sun().extend(0.) })
        .unwrap();
}

#[derive(Component)]
pub struct View;

#[derive(Component)]
pub struct Sky {
    airships: bool,
    moving: bool,
}

#[derive(Resource)]
pub struct Stage {
    atlas: Handle<Image>,
    sky: Handle<Mesh>,
    drift: Handle<Mesh>,
    clouds: Handle<Mesh>,
    solids: Handle<StandardMaterial>,
    water: Handle<StandardMaterial>,
    arena: Option<rift_arena::Arena>,
    outlands: Handle<Mesh>,
    scenery: Entity,
    bright: Handle<StandardMaterial>,
    mist: Handle<Mesh>,
    statue_clouds: Entity,
    ocean: Entity,
    chunks: BTreeMap<(i32, i32), Vec<Entity>>,
    pilots: Handle<Mesh>,
    matte: Handle<StandardMaterial>,
    fixed: [Option<(Entity, Handle<Mesh>)>; models::FIXED_BATCHES],
    fixed_cache: models::StaticActors,
    fx: Handle<Mesh>,
    hands: Handle<Mesh>,
    sparks: Vec<Spark>,
    ripples: Vec<(Vec3, f32)>,
    surface_mesh: Handle<Mesh>,
    falls: BTreeMap<(i32, i32), Vec<tiles::water::Fall>>,
    surfaces: BTreeMap<(i32, i32), Vec<tiles::water::Surface>>,
}

struct Spark {
    pos: Vec3,
    vel: Vec3,
    life: f32,
    color: u32,
    size: f32,
}

pub fn init(
    mut commands: Commands,
    images: Res<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let atlas = images.reserve_handle();
    let sky = meshes.reserve_handle();
    let drift = meshes.reserve_handle();
    let solids = materials.add(StandardMaterial {
        base_color_texture: Some(atlas.clone()),
        perceptual_roughness: 0.96,
        reflectance: 0.18,
        ..default()
    });
    let water = materials.add(StandardMaterial {
        base_color_texture: Some(atlas.clone()),
        base_color: Color::WHITE.with_alpha(0.73),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let matte = materials.add(StandardMaterial { perceptual_roughness: 0.92, reflectance: 0.2, ..default() });
    let sky_paint =
        materials.add(StandardMaterial { unlit: true, fog_enabled: false, cull_mode: None, ..default() });
    let bright = materials.add(StandardMaterial { unlit: true, ..default() });
    let compact = cfg!(any(target_arch = "wasm32", target_os = "android", target_os = "ios"));
    let samples = if compact { Msaa::Off } else { Msaa::Sample4 };
    commands.spawn((
        View,
        samples,
        Camera3d::default(),
        ClusterConfig::Single,
        Tonemapping::None,
        Projection::Perspective(PerspectiveProjection { near: 0.045, far: 500., ..default() }),
        Transform::from_xyz(0., 24., 34.).looking_at(vec3(11., 10., 0.), Vec3::Y),
    ));
    commands.spawn((
        Camera3d::default(),
        ClusterConfig::Single,
        samples,
        IsDefaultUiCamera,
        Tonemapping::None,
        Camera { order: 1, clear_color: ClearColorConfig::None, ..default() },
        Projection::Perspective(PerspectiveProjection { fov: 1.18, near: 0.025, ..default() }),
        RenderLayers::layer(1),
    ));
    // Only the sun casts shadows. Bevy still allocates a fallback six-face point shadow map.
    commands.insert_resource(PointLightShadowMap { size: 1 });
    commands.insert_resource(GlobalAmbientLight { color: color(0xc6deff), brightness: 1170., ..default() });
    commands.spawn((
        DirectionalLight { illuminance: 3_120., shadows_enabled: true, color: color(0xffe5bf), ..default() },
        CascadeShadowConfigBuilder {
            first_cascade_far_bound: 14.,
            maximum_distance: if compact { 43. } else { 82. },
            num_cascades: if compact { 1 } else { 3 },
            ..default()
        }
        .build(),
        Transform::from_translation(DEFAULT_SUN).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Mesh3d(drift.clone()),
        MeshMaterial3d(sky_paint.clone()),
        Sky { moving: true, airships: true },
        NotShadowCaster,
        NoFrustumCulling,
    ));
    commands.spawn((
        Mesh3d(sky.clone()),
        MeshMaterial3d(sky_paint),
        Sky { moving: false, airships: false },
        NotShadowCaster,
        NoFrustumCulling,
    ));
    let outlands = meshes.reserve_handle();
    let mist = meshes.reserve_handle();
    let veil = materials.add(StandardMaterial {
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        fog_enabled: false,
        // Background mist must sort behind both the chunk water and its
        // separately batched animated extension, even near the world origin.
        depth_bias: -2000.,
        ..default()
    });
    let scenery = commands.spawn((Mesh3d(outlands.clone()), NoFrustumCulling, NotShadowCaster)).id();
    let clouds = meshes.reserve_handle();
    commands.spawn((
        Mesh3d(clouds.clone()),
        MeshMaterial3d(veil.clone()),
        Sky { moving: true, airships: false },
        NotShadowCaster,
        NoFrustumCulling,
    ));
    commands.spawn((Mesh3d(mist.clone()), MeshMaterial3d(veil), NoFrustumCulling, NotShadowCaster));
    let statue_clouds = commands
        .spawn((
            Mesh3d(meshes.add(models::wonder::statue_clouds())),
            MeshMaterial3d(CLOUD_MATERIAL),
            Visibility::Hidden,
            NotShadowCaster,
        ))
        .id();
    let ocean = commands
        .spawn((
            Mesh3d(meshes.add(models::ocean())),
            MeshMaterial3d(materials.add(StandardMaterial {
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 0.92,
                reflectance: 0.2,
                ..default()
            })),
            Visibility::Hidden,
            NotShadowCaster,
        ))
        .id();
    let surface_mesh = meshes.add(Batch::textured().finish());
    commands.spawn((
        Mesh3d(surface_mesh.clone()),
        MeshMaterial3d(water.clone()),
        NoFrustumCulling,
        NotShadowCaster,
    ));
    let pilots = meshes.add(Batch::default().finish());
    let hands = meshes.add(Batch::default().finish());
    let fx = meshes.add(Batch::default().finish());
    commands.spawn((Mesh3d(pilots.clone()), MeshMaterial3d(matte.clone()), NoFrustumCulling));
    commands.spawn((Mesh3d(fx.clone()), MeshMaterial3d(bright.clone()), NoFrustumCulling, NotShadowCaster));
    commands.spawn((
        Mesh3d(hands.clone()),
        MeshMaterial3d(bright.clone()),
        RenderLayers::layer(1),
        NoFrustumCulling,
        NotShadowCaster,
    ));
    commands.insert_resource(Stage {
        atlas,
        sky,
        drift,
        clouds,
        solids,
        water,
        arena: None,
        outlands,
        scenery,
        bright,
        mist,
        statue_clouds,
        ocean,
        chunks: BTreeMap::new(),
        pilots,
        matte,
        fixed: default(),
        fixed_cache: default(),
        fx,
        hands,
        sparks: vec![],
        ripples: vec![],
        surface_mesh,
        falls: BTreeMap::new(),
        surfaces: BTreeMap::new(),
    });
}

pub fn rebuild(
    time: Res<Time>,
    mut commands: Commands,
    mut g: ResMut<Session>,
    mut stage: ResMut<Stage>,
    (mut images, mut basalt): (ResMut<Assets<Image>>, ResMut<Assets<BasaltMaterial>>),
    lights: (Single<(&mut DirectionalLight, &mut Transform)>, ResMut<GlobalAmbientLight>),
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let arena = g.game.state.arena;
    if stage.arena != Some(arena) {
        for entity in std::mem::take(&mut stage.chunks).into_values().flatten() {
            commands.entity(entity).despawn();
        }
        stage.falls.clear();
        stage.surfaces.clear();
        stage.ripples.clear();
        let theme = crate::theme::theme(arena);
        images.insert(stage.atlas.id(), tiles::atlas(&theme)).unwrap();
        let (sky, drift) = models::sky::build(arena, theme.sky);
        meshes.insert(stage.clouds.id(), models::sky::clouds(arena)).unwrap();
        meshes.insert(stage.sky.id(), sky).unwrap();
        meshes.insert(stage.drift.id(), drift).unwrap();
        use rift_arena::Arena::*;
        let (fill, strength, key) = match arena {
            Fjord => (0xb3c5ff, 1080., 2840.),
            Spires => (0xaa8fff, 920., 2280.),
            Highlands => (0xaba9ff, 850., 2240.),
            Breakwater => (0xbdb6e0, 1360., 3100.),
            Caldera => (0xffdbc9, 1460., 0.),
            _ => (0xc6deff, 1170., 3120.),
        };
        let (light, mut ambient) = lights;
        let (mut sun, mut pose) = light.into_inner();
        let direction = if arena == Breakwater { models::sky::breakwater_sun() } else { DEFAULT_SUN };
        *pose = Transform::from_translation(direction).looking_at(Vec3::ZERO, Vec3::Y);
        ambient.color = color(fill);
        ambient.brightness = strength;
        sun.illuminance = key;
        sun.shadows_enabled = arena != Caldera;
        sun.color = color(theme.sun);
        stage.arena = Some(arena);
        commands.entity(stage.ocean).insert(if arena == rift_arena::Arena::Breakwater {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let (outlands, mist) = models::wonder::landscape(arena);
        commands.entity(stage.statue_clouds).insert(if arena == Summit {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let mut scenery = commands.entity(stage.scenery);
        if arena == Caldera {
            // Approximate the lake with broad, shadowless pools of light along both shores.
            scenery.with_children(|lake| {
                for x in [-64., 0., 64.] {
                    for z in [-34., 34.] {
                        lake.spawn((
                            PointLight {
                                color: color(0xff792e),
                                intensity: 6_000_000.,
                                range: 95.,
                                radius: 16.,
                                shadows_enabled: false,
                                ..default()
                            },
                            Transform::from_xyz(x, -14., z),
                        ));
                    }
                }
            });
            scenery.remove::<MeshMaterial3d<StandardMaterial>>().insert(MeshMaterial3d(BASALT_MATERIAL));
        } else {
            scenery
                .despawn_related::<Children>()
                .remove::<MeshMaterial3d<BasaltMaterial>>()
                .insert(MeshMaterial3d(stage.bright.clone()));
        }
        meshes.insert(stage.outlands.id(), outlands).unwrap();
        meshes.insert(stage.mist.id(), mist).unwrap();
    }
    let (t, _) = g.scene_time(&time);
    if arena == rift_arena::Arena::Caldera {
        basalt.get_mut(&BASALT_MATERIAL).unwrap().clock.x = t;
    }
    let dirty = g.game.terrain.take_dirty();
    let mut heights = std::collections::HashMap::new();
    for key in &dirty {
        if let Some(patches) = stage.surfaces.get(key) {
            for patch in patches {
                patch.snapshot(&mut heights, t);
            }
        }
    }
    for (x, z) in dirty {
        if let Some(old) = stage.chunks.remove(&(x, z)) {
            for entity in old {
                commands.entity(entity).despawn();
            }
        }
        let mut ids = Vec::new();
        let (batches, mut surfaces, falls) = tiles::chunk(&g.game.terrain, x, z);
        if falls.is_empty() {
            stage.falls.remove(&(x, z));
        } else {
            stage.falls.insert((x, z), falls);
        }
        if surfaces.is_empty() {
            stage.surfaces.remove(&(x, z));
        } else {
            for patch in &mut surfaces {
                patch.transition(&heights, t);
            }
            stage.surfaces.insert((x, z), surfaces);
        }
        for (i, batch) in batches.into_iter().enumerate() {
            if batch.empty() {
                continue;
            }
            let material = if i == 0 { stage.solids.clone() } else { stage.water.clone() };
            let mut entity = commands.spawn((Mesh3d(meshes.add(batch.finish())), MeshMaterial3d(material)));
            if i == 1 {
                entity.insert(NotShadowCaster);
            }
            ids.push(entity.id());
        }
        stage.chunks.insert((x, z), ids);
    }
}

pub fn camera(
    g: Res<Session>,
    time: Res<Time>,
    mut skies: Query<(&mut Transform, &Sky), Without<View>>,
    view: Single<(&mut Transform, &mut Projection), With<View>>,
) {
    let (mut transform, mut lens) = view.into_inner();
    let Projection::Perspective(lens) = &mut *lens else {
        return;
    };
    let (t, dt) = g.scene_time(&time);
    let arena = g.game.state.arena;
    let large = arena.front() > 0 || arena == rift_arena::Arena::Breakwater;
    lens.far = if large { 1800. } else { 500. };
    if let Some((eye, aim, fov)) = g.film_camera {
        *transform = Transform::from_translation(eye).looking_at(aim, Vec3::Y);
        lens.fov = fov.to_radians();
    } else if !g.on_map() || (arena.imported() && g.game.state.ended.is_some()) {
        use rift_arena::Arena::*;
        let (mut eye, aim, fov) = match arena {
            Sunvault => (vec3(0., 34., 44.), vec3(26., 13., 0.), 52_f32),
            Breakwater => (vec3(-48., 38., 84.), vec3(1., 17., 3.), 62.),
            Crags => (vec3(-16., 42., 46.), vec3(47., 18., 0.), 53.),
            Fjord => (vec3(-13., 57., 62.), vec3(52., 15., 0.), 51.),
            Caldera => (vec3(-10., 57., 56.), vec3(60., 14., 0.), 50.),
            Spires => (vec3(1., 72., 78.), vec3(79., 23., 0.), 51.),
            Highlands => (vec3(-22., 85., 89.), vec3(78., 24., 0.), 51.),
            Summit => (vec3(-16., 101., 136.), vec3(91., 14., 0.), 45.),
        };
        eye.z *= 1. + 0.06 * (t * 0.075).sin();
        *transform = Transform::from_translation(eye).looking_at(aim, Vec3::Y);
        lens.fov = fov.to_radians();
    } else if g.game.state.ended.is_some() {
        let side = g.me().team().sign() as f32;
        let offset = arena.offset() as f32;
        let pos = vec3(side * (39. + offset), 23.5, side * 13.);
        *transform =
            Transform::from_translation(pos).looking_at(vec3(side * (19. + offset), 8.5, 0.), Vec3::Y);
        lens.fov = 66_f32.to_radians();
    } else {
        let p = g.me();
        let bob = if p.alive() { g.walk.sin() * 0.019 } else { 0. };
        let eye = g.view[g.local] + (p.eye() - p.pos) + Vec3::Y * bob;
        let towards = if p.alive() { rift_arena::direction(g.input.yaw, g.input.pitch) } else { p.dir() };
        *transform = Transform::from_translation(eye).looking_to(towards, Vec3::Y);
        let fov = if p.draw > 0 {
            59.
        } else if g.input.held(rift_arena::key::SPRINT) {
            76.
        } else {
            71.
        };
        lens.fov += (f32::to_radians(fov) - lens.fov) * (1. - (-dt * 14.).exp());
    }
    for (mut sky, layer) in &mut skies {
        // Breakwater's ships circle the lake inside the watershed.
        let lake = layer.airships && arena == rift_arena::Arena::Breakwater;
        sky.scale = Vec3::splat(if large && !lake { 4.5 } else { 1. });
        sky.translation = if lake { Vec3::ZERO } else { transform.translation };
        if layer.moving {
            let yaw = if arena == rift_arena::Arena::Summit { 0.07 * (t * 0.09).sin() } else { t * 0.012 };
            sky.rotation = Quat::from_rotation_y(yaw);
            sky.translation.y += sky.scale.y * (t * 0.38).sin() * 1.4;
        }
    }
}

fn outline_piece(mesh: &mut Batch, pos: IVec3, b: Block, paint: u32) {
    let mut draw = |(min, max): (Vec3, Vec3)| {
        models::box_outline(mesh, pos.as_vec3() + (min + max) * 0.5, max - min, paint, 0.021);
    };
    match b {
        Block::Stair(d) => {
            for bounds in d.steps() {
                draw(bounds);
            }
        }
        Block::Ladder(d) => draw(d.rails()),
        Block::Button => draw((vec3(0.18, 0., 0.25), vec3(0.82, 0.19, 0.75))),
        _ => models::outline(mesh, center(pos), 1.006, paint, 0.021),
    }
}

fn sights(mesh: &mut Batch, g: &Session) {
    if !g.on_map() || !g.me().alive() || g.game.state.ended.is_some() {
        return;
    }
    let mut p = g.me().clone();
    p.yaw = g.input.yaw;
    p.pitch = g.input.pitch;
    p.item = g.input.item;
    let w = &g.game.terrain;
    if p.item == Item::Tnt
        && let Some(i) = g.game.state.nearby_cannon(g.local, w)
    {
        let mut c = g.game.state.cannons[i].clone();
        c.yaw = g.input.yaw;
        c.pitch = g.input.pitch;
        let (mut pos, mut vel) = cannon_launch(&c);
        for j in 0..126 {
            vel.y -= CANNON_GRAVITY * DT;
            let dir = vel.normalize();
            if let Some(h) = w.trace(pos, dir, vel.length() * DT, false) {
                models::outline(mesh, center(h.voxel), 1.023, 0xff7848, 0.055);
                break;
            }
            pos += vel * DT;
            if j % 2 == 0 {
                mesh.cube(pos, Vec3::splat(0.105), if c.reload > 0 { 0xb49e96 } else { 0xffdc64 });
            }
            if pos.y < 0. {
                break;
            }
        }
    } else if matches!(
        p.item,
        Item::Brick | Item::Bucket | Item::Tnt | Item::Stair | Item::Button | Item::Ladder
    ) {
        if let Some(pos) = placement(&p, w) {
            // A full cube around a shallow stream would imply it can refill the bucket.
            if p.item == Item::Bucket && matches!(w.flow(pos), Some(Flow::Stream(_))) {
                return;
            }
            let active = p.item == Item::Button && w.get(pos) == Block::Button;
            let paint = if active || g.game.can_place(&p, pos) { 0x8cfff8 } else { 0xe64b42 };
            outline_piece(mesh, pos, construction(&p, w, pos).unwrap_or(Block::Air), paint);
        }
    } else if p.item == Item::Axe
        && let Some(hit) = targeting(&p, w)
    {
        let b = w.get(hit.voxel);
        let paint = if !b.breakable() { 0xe64b42 } else { 0xffea9f };
        outline_piece(mesh, hit.voxel, b, paint);
    }
}

fn particles(stage: &mut Stage, g: &Session, dt: f32, t: f32, batch: &mut Batch) {
    if !g.on_map() {
        stage.sparks.clear();
        stage.ripples.clear();
        return;
    }
    let terrain = &g.game.terrain;
    for event in &g.events {
        if event.kind == Effect::Pour && terrain.flow(cell(event.pos)) == Some(Flow::Source) {
            stage.ripples.push((event.pos, 0.));
        }
        let (n, speed, size, palette) = match event.kind {
            Effect::Blast => (47, 9., 0.38, [0xffd969, 0xff773f, 0x4d4961]),
            Effect::Launch | Effect::Fuse => (10, 3., 0.145, [0xffc142, 0xffffac, 0xe76536]),
            Effect::Save | Effect::Foam | Effect::Pour => (17, 5., 0.18, [0xaeedff, 0x2dafed, 0xeaffff]),
            Effect::Damage | Effect::Impact => (8, 4., 0.09, [0xff806e, 0xffc44c, 0xfff1b3]),
            Effect::DiveHit(_) => (17, 5., 0.12, [0xffd770, 0x92f4ff, 0x20ddff]),
            Effect::Iron => (13, 3.8, 0.15, [0x92b5db, 0xe7fbff, 0xf1c47a]),
            Effect::Mine => (9, 3., 0.13, [0xc99565, 0xffdaa4, 0x99949c]),
            Effect::Spring | Effect::Respawn => (13, 3., 0.12, [0xc58bff, 0xede2ff, 0xbeeaff]),
            Effect::Capture | Effect::Win => {
                (45, 8., 0.27, [0xffec6c, 0xffffff, team_rgb(Team::of(event.actor))])
            }
            _ => continue,
        };
        for i in 0..n {
            let f = i as f32 * 2.39 + t;
            let vel = vec3(f.cos(), 0.42 + (f * 7.31).sin(), f.sin())
                * speed
                * (0.32 + (f * 11.3).cos().abs() * 0.7);
            let pos = event.pos + if event.kind == Effect::Damage { Vec3::Y } else { Vec3::ZERO };
            stage.sparks.push(Spark {
                pos,
                vel,
                life: 0.25 + 0.52 * f.sin().abs(),
                color: palette[i % 3],
                size,
            });
        }
    }
    stage.ripples.retain_mut(|(origin, age)| {
        *age += dt;
        *age < 1.5 && terrain.flow(cell(*origin)) == Some(Flow::Source)
    });
    stage.sparks.retain_mut(|p| {
        p.life -= dt;
        p.pos += p.vel * dt;
        p.vel.y -= 12. * dt;
        if p.life <= 0. {
            return false;
        }
        batch.rotated(
            p.pos,
            Vec3::splat(p.size * p.life),
            Quat::from_euler(EulerRot::XYZ, t, p.pos.y, t * 4.),
            p.color,
        );
        true
    });
}

pub fn draw(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut stage: ResMut<Stage>,
    camera: Single<&Transform, With<View>>,
    g: Res<Session>,
    time: Res<Time>,
) {
    let mut actors = Batch::default();
    let mut hands = Batch::default();
    let mut fx = Batch::default();
    let (t, dt) = g.scene_time(&time);
    let Stage { fixed_cache, fixed, matte, .. } = &mut *stage;
    for (i, batch) in fixed_cache.update(&g) {
        if batch.empty() {
            if let Some((entity, _)) = fixed[i].take() {
                commands.entity(entity).despawn();
            }
        } else if let Some((_, mesh)) = &fixed[i] {
            *meshes.get_mut(mesh).unwrap() = batch.finish();
        } else {
            let mesh = meshes.add(batch.finish());
            let entity =
                commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(matte.clone()), NoFrustumCulling)).id();
            fixed[i] = Some((entity, mesh));
        }
    }
    models::actors(&mut actors, &g, t);
    if g.film_camera.is_none() {
        models::hands(&mut hands, &g);
    }
    models::wonder::birds(&mut fx, g.game.state.arena, t);
    models::wonder::wildlife(&mut fx, g.game.state.arena, t);
    models::sky::weather(&mut fx, g.game.state.arena, camera.translation, t);
    if g.film_camera.is_none() {
        sights(&mut fx, &g);
    }
    particles(&mut stage, &g, dt, t, &mut fx);
    let mut surface = Batch::textured();
    for fall in stage.falls.values().flatten() {
        fall.draw(&mut surface, t);
    }
    for patch in stage.surfaces.values().flatten() {
        patch.draw(&mut surface, t, &stage.ripples);
    }
    for (handle, batch) in
        [(&stage.surface_mesh, surface), (&stage.pilots, actors), (&stage.hands, hands), (&stage.fx, fx)]
    {
        if let Some(mesh) = meshes.get_mut(handle) {
            *mesh = batch.finish();
        }
    }
}
