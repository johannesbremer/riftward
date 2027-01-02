//! Low-poly equipment, articulated pilots, flags, and sky furniture.
use crate::{
    session::Session,
    tiles::{Batch, team_rgb, tint},
};
use bevy::prelude::*;
use rift_arena::{BOW_CHARGE, Cannon, Flag, Item, Player, ShotKind, Team, cannon_launch};

const INK: u32 = 0x182338;
const BOOT: u32 = 0x332a3c;
const GOLD: u32 = 0xffc15d;
const PALE: u32 = 0xfff0cc;
const METAL: u32 = 0x50688a;
const STEEL: u32 = 0xb7d2e8;
const CYAN: u32 = 0x83fff5;

struct Part<'a> {
    mesh: &'a mut Batch,
    pos: Vec3,
    rot: Quat,
    scale: f32,
}

impl<'a> Part<'a> {
    fn new(mesh: &'a mut Batch, pos: Vec3, rot: Quat, scale: f32) -> Self {
        Self { mesh, pos, rot, scale }
    }
    fn add(&mut self, p: Vec3, size: Vec3, c: u32) {
        self.turn(p, size, Quat::IDENTITY, c);
    }
    fn turn(&mut self, p: Vec3, size: Vec3, r: Quat, c: u32) {
        self.mesh.rotated(self.pos + self.rot * (p * self.scale), size * self.scale, self.rot * r, c);
    }
    fn child(&mut self, p: Vec3, r: Quat, k: f32) -> Part<'_> {
        Part::new(self.mesh, self.pos + self.rot * (p * self.scale), self.rot * r, self.scale * k)
    }
}

fn blade(part: &mut Part, team: Team, iron: bool) {
    part.add(Vec3::ZERO, vec3(0.06, 0.27, 0.057), BOOT);
    part.add(vec3(0., -0.123, 0.), vec3(0.087, 0.049, 0.081), GOLD);
    part.add(vec3(0., 0.105, 0.), vec3(0.305, 0.049, 0.109), GOLD);
    part.add(vec3(0., 0.132, 0.), vec3(0.137, 0.079, 0.118), INK);
    part.add(vec3(0., 0.137, 0.059), vec3(0.056, 0.05, 0.012), team_rgb(team));
    for f in [-1., 1.] {
        part.turn(
            vec3(f * 0.154, 0.136, 0.),
            vec3(0.04, 0.096, 0.079),
            Quat::from_rotation_z(-f * 0.36),
            GOLD,
        );
    }
    if iron {
        part.add(vec3(0., 0.418, 0.), vec3(0.168, 0.533, 0.066), STEEL);
        part.add(vec3(0., 0.42, 0.), vec3(0.067, 0.534, 0.076), METAL);
        part.add(vec3(0., 0.703, 0.), vec3(0.115, 0.08, 0.052), 0xe6f8ff);
        for f in [-1., 1.] {
            part.add(vec3(f * 0.074, 0.414, 0.), vec3(0.027, 0.53, 0.071), 0xf4ffff);
            part.turn(
                vec3(f * 0.125, 0.192, 0.),
                vec3(0.042, 0.17, 0.052),
                Quat::from_rotation_z(-0.49 * f),
                STEEL,
            );
        }
    } else {
        part.add(vec3(0., 0.416, 0.), vec3(0.113, 0.512, 0.059), 0x6ab7cc);
        part.add(vec3(-0.034, 0.417, 0.002), vec3(0.053, 0.52, 0.066), 0xc7f5ff);
        part.add(vec3(0.045, 0.417, 0.002), vec3(0.024, 0.52, 0.068), 0xe5faff);
        part.add(vec3(0., 0.706, 0.), vec3(0.077, 0.079, 0.045), 0xbef2ff);
    }
    part.add(vec3(0., 0.774, 0.), vec3(0.039, 0.066, 0.038), 0xf0fffe);
    for j in 0..3 {
        part.turn(
            vec3(0., 0.212 + j as f32 * 0.058, 0.041),
            Vec3::splat(0.024),
            Quat::from_rotation_z(0.78),
            if iron { GOLD } else { CYAN },
        );
    }
}

fn explosive(part: &mut Part) {
    part.add(Vec3::ZERO, Vec3::splat(0.46), 0xe94b35);
    for x in [-0.167, 0., 0.167] {
        part.add(vec3(x, 0., 0.), vec3(0.12, 0.475, 0.48), 0xb52a36);
    }
    part.add(Vec3::ZERO, vec3(0.495, 0.152, 0.499), 0xffcf70);
    part.add(vec3(0., 0.257, 0.), vec3(0.14, 0.045, 0.14), INK);
    part.turn(vec3(0.044, 0.319, 0.), vec3(0.04, 0.17, 0.04), Quat::from_rotation_z(-0.46), BOOT);
    part.add(vec3(0.09, 0.406, 0.), Vec3::splat(0.058), 0xfff39a);
}

fn tool(part: &mut Part, item: Item, p: &Player) {
    let charge = p.draw as f32 / BOW_CHARGE as f32;
    let team = p.team();
    match item {
        Item::Blade => blade(part, team, p.pack.blade),
        Item::Axe => {
            part.add(vec3(0., 0.2, 0.), vec3(0.071, 0.75, 0.07), 0x955338);
            for y in [-0.07, 0.13, 0.49] {
                part.add(vec3(0., y, 0.), vec3(0.092, 0.064, 0.096), GOLD);
            }
            part.add(vec3(-0.055, 0.465, 0.), vec3(0.32, 0.153, 0.115), 0x485a73);
            part.add(vec3(-0.165, 0.45, 0.), vec3(0.159, 0.265, 0.079), 0x8ddcef);
            part.add(vec3(-0.247, 0.45, 0.), vec3(0.062, 0.328, 0.058), 0xdfffff);
            if p.pack.axe {
                part.add(vec3(-0.128, 0.464, 0.), vec3(0.236, 0.263, 0.139), STEEL);
                part.add(vec3(-0.269, 0.459, 0.), vec3(0.075, 0.385, 0.097), 0xffffff);
                part.add(vec3(0.123, 0.461, 0.), vec3(0.157, 0.081, 0.092), STEEL);
                part.add(vec3(-0.147, 0.463, 0.), vec3(0.036, 0.264, 0.143), METAL);
            }
            part.turn(vec3(0., 0.465, 0.078), Vec3::splat(0.082), Quat::from_rotation_z(0.785), GOLD);
        }
        Item::Bow => {
            part.add(Vec3::ZERO, vec3(0.05, 0.26, 0.06), INK);
            for f in [-1., 1.] {
                part.turn(
                    vec3(0., 0.238 * f, 0.041),
                    vec3(0.063, 0.29, 0.071),
                    Quat::from_rotation_x(f * 0.37),
                    0xbd6d38,
                );
                part.turn(
                    vec3(0., 0.422 * f, 0.16),
                    vec3(0.047, 0.225, 0.053),
                    Quat::from_rotation_x(f * 0.88),
                    0xfac25d,
                );
                let pull = charge * 0.24;
                part.turn(
                    vec3(0., 0.25 * f, 0.233 + pull / 2.),
                    vec3(0.009, (0.25 + pull * pull).sqrt(), 0.009),
                    Quat::from_rotation_x(-f * (pull * 2.).atan()),
                    PALE,
                );
            }
            part.add(vec3(-0.049, 0., -0.095 + charge * 0.24), vec3(0.024, 0.024, 0.69), PALE);
            part.add(vec3(-0.049, 0., -0.446 + charge * 0.24), vec3(0.06, 0.063, 0.079), METAL);
        }
        Item::Brick => {
            part.add(vec3(0., 0.111, 0.), Vec3::splat(0.39), team_rgb(team));
            for y in [-0.055, 0.277] {
                part.add(vec3(0., y, 0.), vec3(0.402, 0.033, 0.402), GOLD);
            }
            part.turn(vec3(0., 0.11, 0.2), vec3(0.12, 0.12, 0.006), Quat::from_rotation_z(0.785), PALE);
        }
        Item::Ladder => {
            for dy in [0., 0.14, 0.28, 0.42] {
                part.add(vec3(0., dy, 0.), vec3(0.388, 0.042, 0.032), 0xf1ad5f);
            }
            for side in [-1., 1.] {
                part.add(vec3(side * 0.166, 0.19, 0.), vec3(0.049, 0.613, 0.054), 0x874737);
                for dy in [0., 0.42] {
                    part.add(vec3(side * 0.166, dy, 0.), Vec3::splat(0.062), GOLD);
                }
            }
        }
        Item::Stair => {
            for i in [0., 1.] {
                let back = -i * 0.104;
                part.add(vec3(0., i * 0.19, back), vec3(0.422, 0.19, 0.414 + 2. * back), 0x9b593f);
                part.add(vec3(0., 0.078 + i * 0.19, back), vec3(0.428, 0.056, 0.42 + 2. * back), 0xe8a361);
                for sign in [-1., 1.] {
                    part.add(vec3(sign * 0.163, i * 0.19, 0.209 + 2. * back), Vec3::splat(0.031), GOLD);
                }
            }
        }
        Item::Button => {
            part.add(vec3(0., 0.11, 0.), vec3(0.365, 0.28, 0.081), INK);
            part.add(vec3(0., 0.11, 0.04), vec3(0.323, 0.245, 0.043), 0x9f6135);
            part.add(vec3(0., 0.11, 0.069), vec3(0.245, 0.171, 0.052), GOLD);
            part.add(vec3(0., 0.11, 0.101), vec3(0.135, 0.041, 0.021), PALE);
        }
        Item::Bucket => {
            part.add(vec3(0., 0.029, 0.), vec3(0.263, 0.24, 0.263), METAL);
            part.add(vec3(0., 0.14, 0.), vec3(0.311, 0.065, 0.311), PALE);
            part.add(
                vec3(0., 0.176, 0.),
                vec3(0.255, 0.018, 0.255),
                if p.refill > 0 { INK } else { 0x13d7fc },
            );
            if p.refill == 0 {
                // Water spilling over the rim stays visible from the side.
                part.add(vec3(0., 0.105, 0.), vec3(0.319, 0.063, 0.319), 0x13d7fc);
                for side in [-1., 1.] {
                    part.add(vec3(0.14 * side, 0.045, 0.), vec3(0.032, 0.105, 0.061), 0x139bdd);
                }
            }
            part.add(vec3(0., -0.09, 0.), vec3(0.242, 0.064, 0.242), GOLD);
            for f in [-1., 1.] {
                part.add(vec3(0.154 * f, 0.19, 0.), vec3(0.019, 0.199, 0.041), GOLD);
            }
            part.add(vec3(0., 0.281, 0.), vec3(0.319, 0.035, 0.043), GOLD);
        }
        Item::Tnt => explosive(&mut part.child(Vec3::Y * 0.112, Quat::IDENTITY, 0.77)),
    }
}

pub fn hands(mesh: &mut Batch, g: &Session) {
    let me = g.me();
    if !g.on_map() || !me.alive() || g.game.state.ended.is_some() {
        return;
    }
    let item = g.input.item;
    let swing = if me.mining.is_some() {
        0.38 + (g.running_time * 20.).sin() * 0.34
    } else {
        (g.attack * std::f32::consts::PI).sin()
    };
    let bob = g.walk.sin() * 0.012;
    let pos = vec3(0.362 - swing * 0.185, -0.293 + bob - swing * 0.062, -0.522 - swing * 0.118);
    let rot = if item == Item::Bow {
        Quat::from_rotation_z(-0.08)
    } else {
        Quat::from_euler(EulerRot::YXZ, -0.34, -0.55 - swing * 0.98, -0.24 + 0.97 * swing)
    };
    let mut arm = Part::new(mesh, pos, rot, 0.62);
    arm.add(vec3(0., -0.106, 0.118), vec3(0.172, 0.175, 0.36), INK);
    arm.add(vec3(0., -0.103, 0.085), vec3(0.181, 0.188, 0.103), team_rgb(me.team()));
    arm.add(vec3(0., -0.062, 0.00), vec3(0.195, 0.138, 0.142), 0x754938);
    arm.add(vec3(0., -0.085, 0.161), vec3(0.198, 0.191, 0.041), GOLD);
    if me.pack.plate {
        arm.add(vec3(0., -0.097, 0.21), vec3(0.202, 0.2, 0.059), STEEL);
    }
    tool(&mut arm, item, me);
}

// The arrow points down local -Z. Cancel arm swing, then aim along body +X.
fn bow_grip(pitch: f32, arm_angle: f32) -> Quat {
    Quat::from_rotation_z(pitch - arm_angle) * Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)
}

fn pilot(mesh: &mut Batch, p: &Player, pos: Vec3, time: f32) {
    let team = p.team();
    let dye = team_rgb(team);
    let rot = Quat::from_rotation_y(-p.yaw);
    let stride = ((time * 14.) + p.id as f32).sin() * (p.vel.with_y(0.).length() * 0.115).min(0.8);
    let crouch = if p.sneaking { 0.19 } else { 0. };
    let mut body = Part::new(mesh, pos - Vec3::Y * crouch, rot, 1.);
    for side in [-1., 1.] {
        let leg = Quat::from_rotation_z(side * stride);
        let mut limb = body.child(vec3(0., 0.625, side * 0.139), leg, 1.);
        limb.add(vec3(0., -0.207, 0.), vec3(0.266, 0.42, 0.217), METAL);
        limb.add(vec3(0.039, -0.483 + crouch * 0.5, 0.), vec3(0.343, 0.271 - crouch, 0.24), BOOT);
        limb.add(vec3(0., -0.353, 0.), vec3(0.298, 0.079, 0.239), GOLD);
    }
    body.add(vec3(0., 0.938, 0.), vec3(0.364, 0.623, 0.539), dye);
    body.add(vec3(0., 0.729, 0.), vec3(0.386, 0.134, 0.566), INK);
    body.add(vec3(0.192, 0.729, 0.), vec3(0.038, 0.112, 0.141), GOLD);
    body.add(vec3(-0.21, 0.959, 0.), vec3(0.132, 0.631, 0.51), dye);
    body.turn(vec3(-0.289, 0.568, 0.), vec3(0.086, 0.343, 0.51), Quat::from_rotation_z(-0.37), dye);
    body.add(vec3(0., 1.24, 0.), vec3(0.482, 0.139, 0.585), GOLD);
    if p.pack.plate {
        body.add(vec3(0.03, 1.034, 0.), vec3(0.422, 0.364, 0.579), STEEL);
        body.add(vec3(0.025, 0.869, 0.), vec3(0.416, 0.116, 0.575), METAL);
        body.turn(vec3(0.245, 1.04, 0.), vec3(0.032, 0.196, 0.196), Quat::from_rotation_x(0.785), dye);
        body.turn(vec3(0.26, 1.04, 0.), vec3(0.04, 0.095, 0.095), Quat::from_rotation_x(0.785), GOLD);
    }
    for side in [-1., 1.] {
        let active = side > 0. && (p.draw > 0 || p.cooldown > 6 || p.mining.is_some());
        let angle = if active { 1.2 } else { 0.28 - side * stride * 0.58 };
        let mut arm = body.child(vec3(0., 1.159, side * 0.392), Quat::from_rotation_z(angle), 1.);
        arm.add(vec3(0., -0.206, 0.), vec3(0.238, 0.456, 0.217), INK);
        arm.add(vec3(0., -0.025, 0.), vec3(0.319, 0.23, 0.291), dye);
        if p.pack.plate {
            arm.add(vec3(0., 0.023, 0.), vec3(0.349, 0.179, 0.321), STEEL);
            arm.add(vec3(0., -0.047, 0.), vec3(0.36, 0.056, 0.332), METAL);
        }
        arm.add(vec3(0., -0.34, 0.), vec3(0.26, 0.087, 0.25), GOLD);
        arm.add(vec3(0., -0.509, 0.), vec3(0.241, 0.25, 0.225), 0x815134);
        if side > 0. {
            let grip =
                if p.item == Item::Bow { bow_grip(p.pitch, angle) } else { Quat::from_rotation_z(-0.68) };
            tool(&mut arm.child(vec3(0.17, -0.51, 0.), grip, 0.89), p.item, p);
        }
    }
    let mut head = body.child(vec3(0., 1.51, 0.), Quat::from_rotation_z(p.pitch * 0.75), 1.);
    head.add(Vec3::ZERO, vec3(0.498, 0.468, 0.499), INK);
    head.add(vec3(0., 0.16, 0.), vec3(0.55, 0.209, 0.568), dye);
    if p.pack.plate {
        head.add(vec3(0., 0.213, 0.), vec3(0.575, 0.122, 0.583), STEEL);
        head.add(vec3(0., 0.229, 0.), vec3(0.583, 0.123, 0.152), dye);
    }
    head.add(vec3(-0.023, 0.06, 0.), vec3(0.636, 0.058, 0.57), GOLD);
    head.add(vec3(-0.063, 0.283, 0.), vec3(0.417, 0.099, 0.104), GOLD);
    for side in [-1., 1.] {
        head.add(vec3(0.25, -0.02, 0.124 * side), vec3(0.033, 0.072, 0.116), PALE);
        head.add(vec3(-0.08, -0.06, side * 0.249), vec3(0.353, 0.277, 0.07), dye);
    }
}

fn carried_flag(mesh: &mut Batch, pos: Vec3, player: &Player, team: Team, time: f32) {
    let yaw = Quat::from_rotation_y(-player.yaw);
    let base = pos - Vec3::Y * if player.sneaking { 0.19 } else { 0. };
    let mut back = Part::new(mesh, base, yaw, 1.);
    // The top of the extension meets the standard mast just below its origin.
    let socket = vec3(-0.385, 0.84, 0.10);
    back.add(socket + Vec3::Y * 0.44, vec3(0.043, 0.88, 0.043), GOLD);
    for height in [0.91, 1.18] {
        back.add(vec3(-0.29, height, socket.z), vec3(0.23, 0.082, 0.18), INK);
        back.add(vec3(socket.x, height, socket.z), vec3(0.105, 0.083, 0.105), GOLD);
    }
    let origin = base + yaw * socket + Vec3::Y * 0.88;
    mast(mesh, origin, 0.46);
    pennant(mesh, origin, team, 0.46, time);
}

fn mast(mesh: &mut Batch, pos: Vec3, scale: f32) {
    let mut mast = Part::new(mesh, pos, Quat::from_rotation_y(-0.35), scale);
    mast.add(vec3(0., 1.56, 0.), vec3(0.092, 3.2, 0.092), GOLD);
    mast.turn(vec3(0., 3.244, 0.), Vec3::splat(0.166), Quat::from_rotation_x(0.785), PALE);
}

fn pennant(mesh: &mut Batch, pos: Vec3, team: Team, scale: f32, time: f32) {
    let dye = team_rgb(team);
    let mut mast = Part::new(mesh, pos, Quat::from_rotation_y(-0.35), scale);
    for j in 0..9 {
        let wave = 0.123 * (j as f32 * 0.64 - time * 3.).sin();
        let height = 0.995 - (j as f32 - 5.).max(0.) * 0.157;
        let z = (j as f32 + 0.5) * 0.178;
        mast.add(vec3(wave, 2.486, z), vec3(0.091, height, 0.182), dye);
        let diamond = 0.44 - (j as f32 - 3.).abs() * 0.155;
        if diamond > 0. {
            mast.add(vec3(wave, 2.486, z), vec3(0.099, diamond, 0.178), PALE);
        }
    }
}

// Use the same positions and visibility for the cached poles and animated cloth.
fn fixed_flags(g: &Session, team: Team) -> impl Iterator<Item = (Vec3, f32)> {
    let s = &g.game.state;
    let main = s.arena.flag_indices(team).filter_map(move |i| match s.flags[i] {
        Flag::Home => Some((s.flag_pos(i), 1.23)),
        Flag::Dropped(pos, _) => Some((pos, 0.65)),
        Flag::Held(_) => None,
    });
    let hidden = g.film_camera.is_none()
        && matches!(s.flags[team as usize], Flag::Held(id) if g.local == id && g.on_map());
    let flank_flags = s.arena == rift_arena::Arena::Sunvault && !hidden;
    let side = team.sign() as f32;
    // Every other capital along the Caldera arcade in build-scenery.py.
    let rim = [(67, -32), (78, -29), (86, -21), (92, -11), (94, 0), (92, 11), (86, 21), (78, 29), (67, 32)];
    let count = if s.arena == rift_arena::Arena::Caldera { rim.len() } else { 0 };
    let banners = rim
        .into_iter()
        .take(count)
        .map(move |(x, z)| (vec3(x as f32 * side + 0.5, 34., z as f32 * side + 0.5), 2.45));
    main.chain(banners).chain([-1., 1.].into_iter().filter(move |_| flank_flags).flat_map(move |flank| {
        [
            (vec3(40. * side + 0.5, 17.92, flank * 8. + 0.5), 1.46),
            (vec3(25. * side + 0.5, 14.57, flank * 6. + 0.5), 0.85),
        ]
    }))
}

// Thin runs of foam accelerate over the lip and break up below the cliff.
fn spillway_foam(mesh: &mut Batch, time: f32) {
    for side in [-1., 1.] {
        for bank in [-1., 1.] {
            for i in 0..32 {
                let t = (time * 0.63 + i as f32 * 0.618).fract();
                let z = 14.1 + (i * 13 % 32) as f32 * 0.18;
                let x = 26. - 0.08 - 0.32 * t;
                let pos = vec3(0.5 + side * (x - 0.5), 7.92 - 23. * t * t, 0.5 + bank * (z - 0.5));
                let width = 0.18 * (1. - t);
                mesh.cube(pos, vec3(width, width * (1. + 19. * t), width), 0xbcf6ff);
            }
        }
    }
}

pub fn actors(mesh: &mut Batch, g: &Session, time: f32) {
    let s = &g.game.state;
    if s.arena == rift_arena::Arena::Fjord {
        spillway_foam(mesh, time);
    }
    for p in &s.players {
        if p.alive() && (g.film_camera.is_some() || !g.on_map() || p.id != g.local) {
            let pos = g.view[p.id];
            if g.film_camera.is_none()
                && s.arena.front() > 0
                && (!g.on_map() || g.view[g.local].distance_squared(pos) > 96. * 96.)
            {
                // Keep distant armies legible without animating every piece of equipment.
                mesh.cube(pos + Vec3::Y * 0.68, vec3(0.55, 1.36, 0.42), team_rgb(p.team()));
                mesh.cube(pos + Vec3::Y * 1.57, Vec3::splat(0.44), if p.pack.plate { STEEL } else { PALE });
            } else {
                pilot(mesh, p, pos, time);
            }
        }
    }
    for team in Team::ALL {
        for i in s.arena.flag_indices(team) {
            if let Flag::Held(id) = s.flags[i]
                && (g.film_camera.is_some() || g.local != id || !g.on_map())
            {
                carried_flag(mesh, g.view[id], &s.players[id], team, time);
            }
        }
        for (pos, scale) in fixed_flags(g, team) {
            pennant(mesh, pos, team, scale, time);
        }
    }
    for shot in &s.shots {
        if shot.kind == ShotKind::Embedded {
            continue;
        }
        if shot.kind == ShotKind::Arrow {
            arrow(mesh, shot.pos, shot.vel, Team::of(shot.owner));
        } else {
            let spin = Quat::from_rotation_y(time * 2.7);
            let scale = if shot.kind == ShotKind::Tnt { 1.42 } else { 0.88 };
            explosive(&mut Part::new(mesh, shot.pos, spin, scale));
            if shot.fuse % 8 < 3 {
                mesh.rotated(shot.pos, Vec3::splat(0.492 * scale), spin, 0xffef99);
            }
        }
    }
}

fn cannon(mesh: &mut Batch, c: &Cannon, naval: bool) {
    let (pos, vel) = cannon_launch(c);
    let mut cannon = Part::new(mesh, pos, Quat::from_rotation_arc(Vec3::Z, vel.normalize()), 1.);
    if naval {
        cannon.add(vec3(0., 0., 0.78), vec3(0.69, 0.69, 2.85), 0x202336);
        for z in [-0.46, 0.23, 1.63, 2.2] {
            cannon.add(vec3(0., 0., z), vec3(0.78, 0.78, 0.14), GOLD);
        }
        cannon.add(vec3(0., 0., 2.28), vec3(0.54, 0.54, 0.06), 0x111320);
        return;
    }
    cannon.add(vec3(0., 0., 0.276), vec3(0.497, 0.498, 1.481), INK);
    for z in [-0.343, 0.782, 0.957] {
        cannon.add(vec3(0., 0., z), vec3(0.574, 0.574, 0.099), GOLD);
    }
    cannon.add(vec3(0., 0., 1.022), vec3(0.361, 0.361, 0.04), 0x13182d);
    cannon.add(vec3(0., 0., -0.482), vec3(0.274, 0.271, 0.051), GOLD);
}

fn arrow(mesh: &mut Batch, pos: Vec3, vel: Vec3, team: Team) {
    let rot = Quat::from_rotation_arc(Vec3::Z, vel.normalize());
    let mut arrow = Part::new(mesh, pos, rot, 1.);
    arrow.add(vec3(0., 0., -0.65), vec3(0.081, 0.081, 1.22), GOLD);
    arrow.add(vec3(0., 0., -0.13), Vec3::splat(0.18), METAL);
    arrow.add(vec3(0., 0., -0.025), Vec3::splat(0.11), PALE);
    for size in [vec3(0.05, 0.31, 0.32), vec3(0.31, 0.05, 0.32)] {
        arrow.add(vec3(0., 0., -1.10), size, PALE);
        arrow.add(vec3(0., 0., -1.22), size.with_z(0.10), team_rgb(team));
    }
}

/// Only values that alter the fixed geometry. A ticking fuse or reload
/// must not invalidate an otherwise identical asset.
#[derive(Clone, Copy, PartialEq)]
enum Fixed {
    Cannon(IVec3, f32, f32),
    Mast(Vec3, f32),
    Arrow(Vec3, Vec3, Team),
}

// Consecutive shots tend to land and expire together. Group them by ID
// range so removing an old shot never shifts the rest into different meshes.
pub const FIXED_BATCHES: usize = 16;

#[derive(Default)]
pub struct StaticActors {
    parts: [Vec<Fixed>; FIXED_BATCHES],
    split: bool,
}

impl StaticActors {
    pub fn update(&mut self, g: &Session) -> impl Iterator<Item = (usize, Batch)> {
        let s = &g.game.state;
        // Keep small fights in one draw. Hysteresis avoids repeatedly moving
        // all the arrows when the shot count hovers around the threshold.
        let was_split = self.split;
        self.split = s.shots.len() > if was_split { 96 } else { 192 };
        // Visit the old batches once on the way back to a single draw.
        let active = if self.split || was_split { FIXED_BATCHES } else { 1 };
        let mut lengths = [0; FIXED_BATCHES];
        let mut dirty = [false; FIXED_BATCHES];
        let mut push = |i: usize, part: Fixed| {
            let parts = &mut self.parts[i];
            let at = lengths[i];
            if parts.get(at) != Some(&part) {
                dirty[i] = true;
                parts.truncate(at);
                parts.push(part);
            }
            lengths[i] += 1;
        };
        for c in &s.cannons {
            push(0, Fixed::Cannon(c.cell, c.yaw, c.pitch));
        }
        for team in Team::ALL {
            for (pos, scale) in fixed_flags(g, team) {
                push(0, Fixed::Mast(pos, scale));
            }
        }
        for a in &s.shots {
            if a.kind == ShotKind::Embedded {
                let i = if self.split { a.id as usize / 64 % FIXED_BATCHES } else { 0 };
                push(i, Fixed::Arrow(a.pos, a.vel, Team::of(a.owner)));
            }
        }
        self.parts[..active].iter_mut().enumerate().filter_map(move |(i, parts)| {
            if !dirty[i] && parts.len() == lengths[i] {
                return None;
            }
            parts.truncate(lengths[i]);
            let mut batch = Batch::default();
            if i == 0 {
                for c in &s.cannons {
                    cannon(&mut batch, c, s.arena == rift_arena::Arena::Breakwater);
                }
            }
            for &part in parts.iter() {
                match part {
                    Fixed::Mast(pos, scale) => mast(&mut batch, pos, scale),
                    Fixed::Arrow(pos, vel, team) => arrow(&mut batch, pos, vel, team),
                    Fixed::Cannon(..) => (),
                }
            }
            Some((i, batch))
        })
    }
}

pub fn outline(mesh: &mut Batch, pos: Vec3, size: f32, color: u32, width: f32) {
    box_outline(mesh, pos, Vec3::splat(size), color, width);
}

pub fn box_outline(mesh: &mut Batch, pos: Vec3, size: Vec3, color: u32, width: f32) {
    for axis in 0..3 {
        for a in [-0.5, 0.5] {
            for b in [-0.5, 0.5] {
                let mut offset = Vec3::ZERO;
                offset[(axis + 1) % 3] = a * size[(axis + 1) % 3];
                offset[(axis + 2) % 3] = b * size[(axis + 2) % 3];
                let mut extent = Vec3::splat(width);
                extent[axis] = size[axis] + width;
                mesh.cube(pos + offset, extent, color);
            }
        }
    }
}

pub mod sky;

pub mod wonder;

/// Static ocean, separate from the bucket simulation. The same plane defines
/// the lethal surface in the arena. Use broad swells and short whitecaps.
pub fn ocean() -> Mesh {
    let mut m = Batch::default();
    let y = rift_arena::SEA_LEVEL;
    // Keep fine sampling between ships. Stretch the outer rows to the horizon
    // so the swells and the sunrise reflection share a continuous surface.
    let axis = |i: i32| {
        let t = i as f32;
        t * (1.45 + 0.00015 * t * t + 0.0024 * (t.abs() - 69.).max(0.).powi(2))
    };
    let surface = |i: i32, j: i32| {
        let x = axis(i);
        let z = axis(j) - 3.95 * (-j as f32 - 81.).max(0.).powi(2);
        let r = x.hypot(z);
        let ripple = sky::sample(((i + 96) * 211 + j + 96) as u32);
        let swell =
            (0.27 * z + 0.06 * x + (x * 0.17).cos()).sin() + (z * 0.74 - 0.23 * x).cos() * 0.52 + ripple
                - 0.5;
        let wave = (1. - r / 240.).clamp(0., 1.);
        let reef =
            (0.5 + 0.2 * (0.115 * x + 0.06 * z).sin() + 0.15 * (0.09 * z - 0.05 * x).cos() + 0.09 * swell)
                .clamp(0., 1.);
        let hull = ((x.abs() - 23.).abs() * 0.075).max((z.abs() - 22.) * 0.09).clamp(0., 1.);
        let water = Vec4::from(tint(0x144063, 1.)).lerp(tint(0x12bab3, 1.).into(), reef * reef * hull);
        let distant = ((r - 105.) / 225.).clamp(0., 1.);
        let water = water.lerp(tint(0x64547d, 1.).into(), distant);
        let glint = ((-z - 22.) / 88.).clamp(0., 1.)
            * (1. - (x + 0.15 * z + swell * 3.).abs() / (9. + r * 0.13)).max(0.);
        let reflection = Vec4::from(tint(0xff7632, 1.)).lerp(tint(0xffea8c, 1.).into(), glint * ripple);
        let lake = water.lerp(reflection, glint * (0.49 + 0.51 * ripple));
        // Fade into the eye-level ocean beyond the last headland.
        let offshore = ((-z - 710.) / 550.).clamp(0., 1.);
        let c = lake.with_w(1. - offshore * offshore * (3. - 2. * offshore));
        (vec3(x, y + 0.05 * swell * wave, z), c.to_array())
    };
    let mut row: Vec<_> = (-96..=96).map(|i| surface(i, -96)).collect();
    for j in -95..=96 {
        let mut left = surface(-96, j);
        for i in -95..=96 {
            let k = (i + 96) as usize;
            let right = surface(i, j);
            let corners = [row[k - 1], left, right, row[k]];
            m.quad(corners.map(|c| c.0), Vec3::Y, corners.map(|c| c.1), 0);
            row[k - 1] = left;
            left = right;
        }
        row[192] = left;
    }
    for i in 0..1650 {
        let x = (sky::sample(i + 11) - 0.5) * 330.;
        let z = (sky::sample(i + 2021) - 0.5) * 345.;
        let p = vec3(x, y + 0.115, z);
        let len = 0.45 + sky::sample(i + 501) * 2.8;
        let color = if z < -28. && (x + 0.15 * z).abs() < 17. { 0xffcc79 } else { 0x7ed2dc };
        m.quad(
            [p, p + Vec3::Z * 0.12, p + vec3(len, 0., 0.2), p + Vec3::X * len],
            Vec3::Y,
            [tint(color, 0.75); 4],
            0,
        );
    }
    m.finish()
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{Options, Page};
    use rift_arena::{Arena, Game, Shot};

    #[test]
    fn bow_tracks_aim_through_arm_swing() {
        for (yaw, pitch) in [(0., 0.), (1.7, -0.5), (-2.1, 0.82)] {
            for angle in [-0.18, 0.28, 1.2] {
                let arm = Quat::from_rotation_y(-yaw) * Quat::from_rotation_z(angle);
                let arrow = arm * bow_grip(pitch, angle) * Vec3::NEG_Z;
                assert!(arrow.distance(rift_arena::direction(yaw, pitch)) < 1e-5);
            }
        }
    }

    #[test]
    fn fixed_geometry_changes_only_when_visible_parts_change() {
        let mut g = Session::new(&Options::default());
        g.game = Game::on_map(Arena::Sunvault);
        let mut cache = StaticActors::default();
        assert!(cache.update(&g).next().is_some());
        g.game.state.cannons[0].reload = 12;
        g.game.state.shots.push(Shot {
            id: 1,
            owner: 0,
            kind: ShotKind::Arrow,
            pos: Vec3::ONE,
            vel: Vec3::NEG_Y,
            fuse: 78,
        });
        assert!(cache.update(&g).next().is_none());
        g.game.state.cannons[0].pitch += 0.1;
        assert!(cache.update(&g).next().is_some());
        g.game.state.shots[0].kind = ShotKind::Embedded;
        assert!(cache.update(&g).next().is_some());
        g.game.state.shots[0].fuse -= 1;
        assert!(cache.update(&g).next().is_none());
        g.game.state.shots[0].owner = 1;
        assert!(cache.update(&g).next().is_some());
        g.game.state.shots.clear();
        assert!(cache.update(&g).next().is_some());
        g.game = Game::on_map(Arena::Summit);
        assert!(cache.update(&g).next().is_some());
    }

    #[test]
    fn embedded_batches_replace_only_changed_geometry_and_clear_on_reset() {
        let mut g = Session::new(&Options::default());
        g.game = Game::on_map(Arena::Summit);
        let mut cache = StaticActors::default();
        let mut counts = [0; FIXED_BATCHES];
        let mut update = |g: &Session| {
            let mut changed = Vec::new();
            for (i, batch) in cache.update(g) {
                counts[i] = batch.finish().count_vertices();
                changed.push(i);
            }
            (changed, counts.iter().sum::<usize>())
        };
        let (_, base) = update(&g);
        g.game.state.shots = (0..1100)
            .map(|id| Shot {
                id,
                owner: 0,
                kind: ShotKind::Embedded,
                pos: Vec3::X * id as f32,
                vel: Vec3::NEG_Y,
                fuse: 100,
            })
            .collect();
        let arrow = 7 * 24;
        assert_eq!(update(&g), ((0..FIXED_BATCHES).collect(), base + 1100 * arrow));
        g.game.state.shots[140].fuse -= 1;
        assert!(update(&g).0.is_empty());
        g.game.state.shots.remove(140);
        assert_eq!(update(&g), (vec![2], base + 1099 * arrow));
        g.game.state.shots[300].owner = 1;
        assert_eq!(update(&g).0, [4]);
        g.game.state.shots.truncate(80);
        assert_eq!(update(&g).1, base + 80 * arrow);
        g.game.state.shots.clear();
        assert_eq!(update(&g), (vec![0], base));
        assert!(update(&g).0.is_empty());
    }

    #[test]
    fn caldera_pennants_sit_on_the_arcade_and_stay_when_the_flag_is_taken() {
        let mut g = Session::new(&Options::default());
        g.game = Game::on_map(Arena::Caldera);
        for team in Team::ALL {
            g.game.state.flags[team as usize] = Flag::Held(0);
            assert_eq!(fixed_flags(&g, team).count(), 9);
            for (pos, _) in fixed_flags(&g, team) {
                let base = pos.floor().as_ivec3();
                assert!(g.game.terrain.get(base - IVec3::Y).full());
                assert_eq!(g.game.terrain.get(base), rift_arena::world::Block::Air);
            }
        }
    }

    #[test]
    fn flag_poles_follow_cloth_visibility_and_ignore_return_timers() {
        let mut g = Session::new(&Options::default());
        g.game = Game::on_map(Arena::Sunvault);
        g.page = Page::Play;
        g.local = 1;
        let team = Team::of(0);
        let mut cache = StaticActors::default();
        assert_eq!(fixed_flags(&g, team).count(), 5);
        assert!(cache.update(&g).next().is_some());
        g.game.state.flags[team as usize] = Flag::Held(g.local);
        assert_eq!(fixed_flags(&g, team).count(), 0);
        assert!(cache.update(&g).next().is_some());
        g.local = 0;
        assert_eq!(fixed_flags(&g, team).count(), 4);
        assert!(cache.update(&g).next().is_some());
        g.view[1] += Vec3::X;
        assert!(cache.update(&g).next().is_none());
        g.game.state.flags[team as usize] = Flag::Dropped(Vec3::Y, 10);
        assert!(cache.update(&g).next().is_some());
        g.game.state.flags[team as usize] = Flag::Dropped(Vec3::Y, 9);
        assert!(cache.update(&g).next().is_none());
        g.game.state.flags[team as usize] = Flag::Home;
        assert!(cache.update(&g).next().is_some());
    }
}
