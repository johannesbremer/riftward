//! One exposed-face mesh per dirty chunk and material. A small generated tile atlas
//! gives each surface a readable silhouette and pattern without per-voxel entities.
pub mod water;

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    mesh::Indices,
    prelude::*,
    render::render_resource::{Extent3d, PrimitiveTopology, TextureDimension, TextureFormat},
};
use rift_arena::{
    Team,
    world::{
        Block::{self, *},
        CHUNK, Terrain, center,
    },
};

pub fn color(rgb: u32) -> Color {
    Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

pub fn tint(rgb: u32, k: f32) -> [f32; 4] {
    let c = color(rgb).to_linear();
    [c.red * k, c.green * k, c.blue * k, 1.]
}

pub fn team_rgb(team: Team) -> u32 {
    if team == Team::Tide { 0x16c9ee } else { 0xff6945 }
}

pub fn pixels(width: u32, height: u32, data: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d { width, height, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}

const TILE: u32 = 16;
const FALL: u32 = TURF_SIDE + 1;
const TILES: u32 = FALL + 1;
const PLAIN_IRON: u32 = BLOCKS.len() as u32;
const TURF_SIDE: u32 = PLAIN_IRON + 1;
const BLOCKS: [Block; 28] = [
    Air, Basalt, Stone, Turf, Soil, Tile, Beam, Copper, Plank, Tide, Flare, Anchor, Spring, Water, Cannon,
    Bark, Leaf, Bloom, Lamp, Iron, Bedrock, Glass, Marble, Slate, Patina, Cedar, Fluted, Brick,
];

pub fn atlas(p: &crate::theme::Theme) -> Image {
    let mut data = Vec::new();
    for y in 0..TILE as i32 {
        for tile in 0..TILES {
            for x in 0..TILE as i32 {
                data.extend_from_slice(&texel(p, tile, x, y));
            }
        }
    }
    pixels(TILES * TILE, TILE, data)
}

fn texel(p: &crate::theme::Theme, tile: u32, x: i32, y: i32) -> [u8; 4] {
    let h = |x: i32, y: i32| (x * 137 + y * 677 + x * y * 77 + x * x * 39 + y * y * 13).rem_euclid(113);
    let noise = h(x, y);
    let patch = h(x / 3, y / 2);
    let edge = x.min(15 - x).min(y).min(15 - y);
    let offset = (noise % 7) - 3 + (patch % 9) - 4;
    let r = (x * 2 - 15).abs() + (y * 2 - 15).abs();
    let mut b = BLOCKS.get(tile as usize).copied().unwrap_or(Air);
    if tile == PLAIN_IRON {
        b = Iron;
    }
    if tile == TURF_SIDE {
        b = if y <= 3 + h(x / 3, 0) % 3 { Turf } else { Soil };
    }
    let mut shade = offset;
    let base: u32 = match b {
        // The animated extension stretches this tile vertically. Carry the
        // same streaks through both ends without a horizontal foam line.
        Air if tile == FALL => {
            shade = h(x, 0) % 12 - 6 + h(x / 3, 0) % 19;
            0x2fc4ea
        }
        Air => 0xffffff,
        Basalt => {
            if y == 0 || y == 8 || (x + (y / 8) * 8) % 16 == 0 {
                shade -= 13;
            }
            p.basalt
        }
        Glass => {
            // The transparent batch also applies the water material's global alpha.
            return if edge == 0 {
                [93, 150, 165, 235]
            } else if matches!(x + y, 8 | 9 | 13 | 24) && edge > 1 {
                [223, 251, 255, 115]
            } else {
                [109, 207, 226, 44]
            };
        }
        Marble => {
            let seam = (x + y / 2 + h(x / 4, y / 3) % 3) % 16;
            shade = offset / 2
                - match seam {
                    0 => 20,
                    1 | 15 => 8,
                    _ => 0,
                };
            if edge == 0 {
                shade -= 6;
            }
            0xe6edf3
        }
        Fluted => {
            shade = offset / 2 + [-36, -15, 6, 12][x as usize % 4];
            0xdbe4ec
        }
        Slate | Brick => {
            let height = if b == Slate { 4 } else { 8 };
            let joint = (x + (y / height) * 8) % 16;
            shade += h((x + (y / height) * 8) / 16, y / height) % 13 - 6;
            if y % height == height - 1 || joint == 15 {
                shade -= 22;
            } else if y % height == 0 {
                shade += 10;
            }
            if b == Slate { 0x30374f } else { 0x547386 }
        }
        Patina => {
            let oxide = h(x / 3, y / 4) + noise / 5;
            if edge == 0 {
                shade -= 25;
            } else if edge == 1 {
                shade += 13;
            }
            match oxide {
                0..=7 => 0xac714b,
                8..=34 => 0x256163,
                35..=84 => 0x328981,
                _ => 0x4ca998,
            }
        }
        Iron => {
            // Brushed steel with a recessed ingot stamp.
            shade = offset / 2 + h(x / 8, y) % 8 - 4;
            if edge == 0 {
                if x == 15 || y == 15 { 0x7793ab } else { 0xe9f9ff }
            } else if tile != PLAIN_IRON && (5..=10).contains(&y) && (4..=11).contains(&(x + (y - 7) / 2)) {
                if y == 5 {
                    0xf5ffff
                } else if y >= 9 {
                    0x546d89
                } else {
                    0x819eb5
                }
            } else {
                if (x + y) % 16 < 4 {
                    shade += 7;
                }
                0xb6cedc
            }
        }
        Bedrock => {
            let slab = h(x / 4, y / 3);
            if edge == 0 {
                0x161b30
            } else if (2..=4).contains(&x.min(15 - x)) && y.min(15 - y) == 2
                || (2..=4).contains(&y.min(15 - y)) && x.min(15 - x) == 2
            {
                0xa59c88
            } else if slab < 37 {
                0x515670
            } else if slab > 79 {
                0x282e48
            } else {
                0x3c4259
            }
        }
        Stair(_) | Ladder(_) | Block::Button => unreachable!("partial blocks use custom geometry"),
        Stone => {
            let strata = (y + h(x / 5, y / 4) % 2) / 4;
            shade += h(x / 6, strata) % 19 - 9;
            if patch < 8 {
                shade -= 14;
            }
            p.stone
        }
        Tile => {
            shade = offset / 2;
            if x == 15 || y == 15 {
                shade -= 16;
            } else if x == 0 || y == 0 {
                shade += 8;
            }
            p.tile
        }
        Turf => {
            if noise < 10 && tile != TURF_SIDE {
                shade += 18;
            }
            p.turf
        }
        Soil => p.soil,
        Beam | Bark => {
            if x % 4 == 0 {
                shade -= 15;
            }
            if h(x, y / 8) % 4 == 0 {
                shade += 14;
            }
            if b == Beam { p.beam } else { p.bark }
        }
        Plank | Cedar => {
            let u = (x + y / 4 * 7) % 16;
            shade = h(u / 6, y) % 13 - 6 + h(0, y / 4) % 11 - 5;
            if y % 4 == 3 || u == 0 {
                shade -= 22;
            } else if y % 4 == 0 {
                shade += 9;
            }
            if b == Cedar { 0xac5c41 } else { p.plank }
        }
        Copper if p.lacquer => {
            shade = offset / 2 + h(x, y / 12) % 10 - 5;
            if x == 0 || x == 15 {
                shade -= 21;
            }
            if y == 0 {
                shade += 7;
            }
            p.copper
        }
        Copper => {
            if edge == 0 {
                shade -= 32;
            }
            if edge == 1 {
                shade += 21;
            }
            if (x == 3 || x == 12) && (y == 3 || y == 12) {
                return [255, 227, 144, 255];
            }
            p.copper
        }
        Tide | Flare => {
            if edge == 0 {
                shade -= 23;
            }
            if edge == 1 && y < 12 {
                shade += 11;
            }
            if (x + y) % 8 == 0 {
                shade += 4;
            }
            if b == Tide { 0x149dc5 } else { 0xe55035 }
        }
        Anchor => {
            if r < 12 || edge == 1 {
                0xffdf7c
            } else {
                0x55415d
            }
        }
        Spring => {
            let arrow = 7 - (x * 2 - 15).abs() / 2;
            if edge == 0 {
                0x725788
            } else if (arrow + y) % 6 <= 2 && edge > 2 {
                0xf3fdff
            } else {
                0xa35df7
            }
        }
        Water => {
            if y == 0 || (h(x / 5, y) > 102 && y % 3 == 0) {
                shade += 45;
            }
            0x2fc4ea
        }
        Cannon => {
            if edge <= 1 || y == 5 {
                0xe7953c
            } else {
                0x344263
            }
        }
        Leaf | Bloom => {
            if h(x / 2, y / 2) < 25 {
                shade += 21;
            }
            if patch < 16 {
                shade -= 27;
            }
            if b == Leaf { p.leaf } else { p.bloom }
        }
        Lamp => {
            if edge == 0 {
                0x563444
            } else if edge == 1 || r == 14 {
                0xcb792e
            } else if r <= 6 {
                0xfffadc
            } else {
                p.lamp
            }
        }
    };
    let channel = |shift: u32| (((base >> shift) & 255) as i32 + shade).clamp(0, 255) as u8;
    [channel(16), channel(8), channel(0), 255]
}

#[derive(Default)]
pub struct Batch {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Option<Vec<[f32; 2]>>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

// Each basis is right handed, u cross v = outward normal.
const FACES: [(IVec3, IVec3, IVec3); 6] = [
    (IVec3::X, IVec3::NEG_Z, IVec3::Y),
    (IVec3::NEG_X, IVec3::Z, IVec3::Y),
    (IVec3::Y, IVec3::X, IVec3::NEG_Z),
    (IVec3::NEG_Y, IVec3::X, IVec3::Z),
    (IVec3::Z, IVec3::X, IVec3::Y),
    (IVec3::NEG_Z, IVec3::NEG_X, IVec3::Y),
];

const CORNERS: [(i32, i32); 4] = [(-1, -1), (1, -1), (1, 1), (-1, 1)];

// Bits 0, 1, 2 select the positive X, Y, Z side respectively, in FACES winding order.
const FACE_CORNERS: [[usize; 4]; 6] =
    [[5, 1, 3, 7], [0, 4, 6, 2], [6, 7, 3, 2], [0, 1, 5, 4], [4, 5, 7, 6], [1, 0, 2, 3]];

impl Batch {
    pub fn textured() -> Self {
        Self { uvs: Some(Vec::new()), ..default() }
    }

    pub fn empty(&self) -> bool {
        self.positions.is_empty()
    }

    pub fn unlit_mesh(
        &mut self,
        vertices: impl Iterator<Item = (Vec3, [f32; 4])>,
        indices: impl Iterator<Item = u16>,
    ) {
        self.mesh_with_normals(vertices.map(|(p, c)| (p, Vec3::Y, c)), indices);
    }

    pub fn mesh_with_normals(
        &mut self,
        vertices: impl Iterator<Item = (Vec3, Vec3, [f32; 4])>,
        indices: impl Iterator<Item = u16>,
    ) {
        debug_assert!(self.uvs.is_none());
        let base = self.positions.len() as u32;
        for (point, normal, shade) in vertices {
            self.positions.push(point.to_array());
            self.colors.push(shade);
            self.normals.push(normal.to_array());
        }
        self.indices.extend(indices.map(|i| base + u32::from(i)));
    }

    pub fn quad(&mut self, pos: [Vec3; 4], normal: Vec3, colors: [[f32; 4]; 4], tile: u32) {
        let start = self.positions.len() as u32;
        self.positions.extend(pos.map(|v| v.to_array()));
        self.normals.extend([normal.to_array(); 4]);
        self.colors.extend(colors);
        if let Some(uvs) = &mut self.uvs {
            let x0 = (tile as f32 + 0.006) / TILES as f32;
            let x1 = (tile as f32 + 0.994) / TILES as f32;
            uvs.extend([[x0, 0.994], [x1, 0.994], [x1, 0.006], [x0, 0.006]]);
        }
        let order = if colors[0][0] + colors[2][0] > colors[1][0] + colors[3][0] {
            [0, 1, 3, 1, 2, 3]
        } else {
            [0, 1, 2, 0, 2, 3]
        };
        self.indices.extend(order.map(|i| i + start));
    }

    pub fn cube(&mut self, pos: Vec3, size: Vec3, rgb: u32) {
        self.rotated(pos, size, Quat::IDENTITY, rgb);
    }
    pub fn rotated(&mut self, pos: Vec3, size: Vec3, rot: Quat, rgb: u32) {
        // Three faces share each corner. Keep separate normals and shading at the seams.
        let half = size * 0.5;
        let corners: [Vec3; 8] = std::array::from_fn(|i| {
            let sign = |bit: usize| if i & bit == 0 { -1. } else { 1. };
            pos + rot * (half * vec3(sign(1), sign(2), sign(4)))
        });
        let base = color(rgb).to_linear();
        for ((n, _, _), indices) in FACES.into_iter().zip(FACE_CORNERS) {
            let normal = rot * n.as_vec3();
            let light = 0.84 + 0.14 * normal.y + 0.08 * normal.z;
            let shade = [base.red * light, base.green * light, base.blue * light, 1.];
            self.quad(indices.map(|i| corners[i]), normal, [shade; 4], 0);
        }
    }

    pub fn finish(self) -> Mesh {
        // Batches are always replaced wholesale. Let Bevy move their buffers into the renderer.
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices));
        if let Some(uvs) = self.uvs {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        }
        mesh
    }
}

/// Small build pieces share a batch with the rock faces in their chunk.
fn detail(batch: &mut Batch, pos: Vec3, block: Block) -> bool {
    let c = pos + Vec3::splat(0.5);
    match block {
        Stair(d) => {
            let forward = d.dir().as_vec3();
            let side = forward.cross(Vec3::Y).abs();
            for (i, (min, max)) in d.steps().into_iter().enumerate() {
                let top = pos + (min + max) * 0.5 + Vec3::Y * 0.25;
                let width = side + forward.abs() * 0.5;
                batch.cube(pos + (min + max) * 0.5, max - min, 0x9b593f);
                let nose = top - forward * (0.25 - 0.004 + if i == 0 { 0.25 } else { 0. });
                batch.cube(nose + forward * 0.242 - Vec3::Y * 0.043, width + Vec3::Y * 0.089, 0xe8a361);
                batch.cube(
                    nose + forward * 0.231 + Vec3::Y * 0.002,
                    side + forward.abs() * 0.025 + Vec3::Y * 0.004,
                    0x9b593f,
                );
                for sign in [-1., 1.] {
                    let brace = nose + side * (0.371 * sign) - Vec3::Y * 0.24;
                    batch.cube(brace, side * 0.101 + forward.abs() * 0.027 + Vec3::Y * 0.48, 0x633e3b);
                    batch.cube(brace - forward * 0.015, Vec3::splat(0.062), 0xffc15d);
                }
            }
        }
        Ladder(d) => {
            let forward = d.dir().as_vec3();
            let side = forward.cross(Vec3::Y);
            let base = c + forward * 0.418;
            for dy in [-0.332, 0., 0.332] {
                let rung = base + Vec3::Y * dy;
                batch.cube(rung, side.abs() * 0.72 + forward.abs() * 0.09 + Vec3::Y * 0.102, 0xf1ad5f);
                batch.cube(
                    rung + Vec3::Y * 0.04,
                    side.abs() * 0.63 + forward.abs() * 0.099 + Vec3::Y * 0.024,
                    0xffde8a,
                );
            }
            for sign in [-1., 1.] {
                let rail = base + side * (0.36 * sign);
                batch.cube(rail, vec3(0.112, 1., 0.112), 0x874737);
                for y in [-0.326, 0.326] {
                    batch.cube(rail + Vec3::Y * y, vec3(0.142, 0.109, 0.142), 0xd98941);
                    batch.cube(rail + Vec3::Y * y - forward * 0.063, Vec3::splat(0.058), 0xffdc79);
                }
            }
        }
        Block::Button => {
            let plate = c - Vec3::Y * 0.456;
            batch.cube(plate, vec3(0.64, 0.085, 0.5), 0x161d31);
            batch.cube(plate + Vec3::Y * 0.046, vec3(0.57, 0.046, 0.435), 0x9f6135);
            batch.cube(plate + Vec3::Y * 0.091, vec3(0.42, 0.065, 0.33), 0xffc951);
            batch.cube(plate + Vec3::Y * 0.13, vec3(0.24, 0.015, 0.068), 0xfff7be);
        }
        _ => return false,
    }
    true
}

// Small details belong to the supporting voxel's mesh. Covering or
// mining the block automatically removes them on the next chunk rebuild.
fn understory(batch: &mut Batch, arena: rift_arena::Arena, p: IVec3) {
    use rift_arena::Arena::*;
    let seed = (p.x * 71 + p.z * 53 + p.x * p.z * 13 + p.y * 19).rem_euclid(997);
    if seed % 13 != 0 {
        return;
    }
    let foot = center(p) + Vec3::Y * 0.5;
    let k = 0.65 + (seed % 7) as f32 * 0.065;
    match arena {
        Crags | Highlands => {
            let cap = if arena == Crags { 0xf14b50 } else { 0xf38bb9 };
            for (dx, dz, size) in [(-0.15, 0., 0.38), (0.21, 0.12, 0.24)] {
                let base = foot + vec3(dx, 0., dz);
                let h = size * k;
                batch.cube(base + Vec3::Y * h * 0.42, vec3(0.1, h * 0.84, 0.1), 0xffe6ce);
                batch.cube(base + Vec3::Y * h, vec3(h, h * 0.36, h), cap);
                batch.cube(base + Vec3::Y * h * 1.22, vec3(h * 0.5, h * 0.1, h * 0.5), 0xffefcf);
            }
        }
        Fjord if p.z.abs() >= 21 => {
            for j in -1..=1 {
                let x = j as f32;
                let h = k * (0.52 - 0.18 * x.abs());
                let rot = Quat::from_rotation_z(-0.35 * x);
                let base = foot + Vec3::X * x * 0.14;
                batch.rotated(base + rot * Vec3::Y * h * 0.48, vec3(0.15, h, 0.15), rot, 0x68dffc);
                batch.rotated(base + rot * Vec3::Y * h, Vec3::splat(0.115), rot, 0xd5ffff);
            }
        }
        _ => (),
    }
}

pub fn chunk(w: &Terrain, x: i32, z: i32) -> ([Batch; 2], Vec<water::Surface>, Vec<water::Fall>) {
    let mut falls = Vec::new();
    let mut surfaces = Vec::new();
    let mut batches = [Batch::textured(), Batch::textured()];
    let bounds = w.arena.bounds();
    let start = IVec3::new(x * CHUNK - bounds.x, 0, z * CHUNK - bounds.z);
    for y in 0..bounds.y {
        for xi in 0..CHUNK {
            for zi in 0..CHUNK {
                let p = start + IVec3::new(xi, y, zi);
                let b = w.get(p);
                if b == Air {
                    continue;
                }
                let liquid = b == Water;
                // Continue the falls below the playable world, fading into the mist.
                let waterfall = liquid
                    && w.get(p + IVec3::Y) == Water
                    && (0..y).rev().all(|below| w.get(IVec3::new(p.x, below, p.z)) == Air);
                let batch = &mut batches[usize::from(liquid || b == Glass)];
                if detail(batch, p.as_vec3(), b) {
                    continue;
                }
                if b == Turf && w.get(p + IVec3::Y) == Air {
                    understory(batch, w.arena, p);
                }
                if w.arena == rift_arena::Arena::Fjord
                    && y >= 12
                    && matches!(b, Tile | Beam | Copper | Plank | Stone)
                    && w.get(p + IVec3::Y) == Air
                {
                    // Shallow steps of windblown snow on the dam and galleries.
                    let drift = (p.x as f32 * 0.6 + (p.z as f32 * 0.45).sin() * 2.).sin();
                    let layers = (2.5 + 1.8 * drift) as i32;
                    if layers > 0 {
                        let h = layers as f32 / 16.;
                        batch.cube(center(p) + Vec3::Y * (0.5 + h * 0.5), vec3(1., h, 1.), 0xf3f8ff);
                    }
                }
                let tile_of = |block| BLOCKS.iter().position(|&id| id == block).expect("missing tile") as u32;
                let base_tile = tile_of(b);
                let surface = liquid && w.get(p + IVec3::Y) != Water;
                if surface
                    && let Some(flow) = w.flow(p)
                    && !w.get(p + IVec3::Y).full()
                {
                    surfaces.push(water::Surface::new(w, p, flow));
                    continue;
                }
                let var = if b == Lamp {
                    3.2
                } else if liquid {
                    1.
                } else {
                    0.953 + ((p.x * 61 + p.z * 127 + y * 163).rem_euclid(11) as f32) * 0.009
                };
                for (n, u, v) in FACES {
                    let neighbor = w.get(p + n);
                    if (neighbor.full() && (neighbor != Glass || b == Glass))
                        || (liquid && neighbor == Water)
                        || (waterfall && n.y < 0)
                    {
                        continue;
                    }
                    let tile = match b {
                        // Broad iron walls need only occasional stamps. Keep small piles marked.
                        Iron if w.arena.imported() && (p.x.abs() + 2 * p.z.abs() + 3 * y) % 5 != 0 => {
                            PLAIN_IRON
                        }
                        Stone | Soil | Turf if w.arena == rift_arena::Arena::Summit && n.y >= 0 => {
                            tile_of(Marble)
                        }
                        Water if n.y == 0 && !surface => FALL,
                        Fluted if n.y != 0 => tile_of(Marble),
                        Turf if n.y == 0 => TURF_SIDE,
                        Turf if n.y == -1 => tile_of(Soil),
                        _ => base_tile,
                    };
                    let pos = CORNERS.map(|(i, j)| {
                        let corner = (n + u * i + v * j).as_vec3() * 0.5;
                        let mut point = center(p) + corner;
                        if surface && corner.y > 0. {
                            point.y -= 0.095;
                        }
                        point
                    });
                    let occludes = |at| {
                        let block = w.get(at);
                        block != Glass && block.solid()
                    };
                    let colors = CORNERS.map(|(i, j)| {
                        let a = occludes(p + n + u * i);
                        let b = occludes(p + n + v * j);
                        let c = occludes(p + n + u * i + v * j);
                        let count = if a && b { 3 } else { a as usize + b as usize + c as usize };
                        let brightness = var * [1., 0.82, 0.68, 0.53][count];
                        [brightness, brightness, brightness, 1.]
                    });
                    batch.quad(pos, n.as_vec3(), colors, tile);
                    if waterfall && n.y == 0 {
                        falls.push(water::Fall {
                            lip: [pos[0], pos[1]],
                            normal: n.as_vec3(),
                            colors: [colors[0], colors[1]],
                            tile,
                        });
                    }
                }
            }
        }
    }
    (batches, surfaces, falls)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_waterfalls_animate_and_fade_from_their_actual_lip() {
        use rift_arena::Arena::*;
        for (arena, x, y, z) in
            [(Sunvault, -33, 0, 16), (Fjord, -26, 0, -17), (Summit, -91, 1, 48), (Summit, -135, 3, -42)]
        {
            let world = Terrain::on_map(arena);
            let b = arena.bounds();
            let (_, _, falls) = chunk(&world, (b.x + x) / CHUNK, (b.z + z) / CHUNK);
            let fall = falls.iter().find(|f| f.lip[0].y == y as f32).unwrap();
            let theme = crate::theme::theme(arena);
            for u in 0..TILE as i32 {
                assert_eq!(texel(&theme, fall.tile, u, 0), texel(&theme, fall.tile, u, TILE as i32 - 1));
            }
            let mut first = Batch::textured();
            let mut later = Batch::textured();
            fall.draw(&mut first, 0.);
            fall.draw(&mut later, 0.5);
            assert_ne!(first.positions[..2], later.positions[..2]);
            assert_eq!(first.positions[2..], later.positions[2..]);
            assert_eq!(first.colors.iter().map(|c| c[3]).collect::<Vec<_>>(), [0., 0., 1., 1.]);
        }
    }

    #[test]
    fn glass_preserves_the_wall_behind_it_and_hides_internal_faces() {
        let mut w = Terrain::new();
        let at = IVec3::new(2, 32, 2);
        w.set(at, Marble);
        let ([wall, _], _, _) = chunk(&w, 6, 3);
        w.set(at + IVec3::X, Glass);
        w.set(at + IVec3::X * 2, Glass);
        let ([solid, panes], _, _) = chunk(&w, 6, 3);
        assert_eq!(solid.indices.len(), wall.indices.len());
        // Two cubes minus two shared faces and the face against the wall.
        assert_eq!(panes.indices.len(), 9 * 6);
    }

    #[test]
    fn shared_corners_preserve_every_face_and_shade() {
        let pos = vec3(7.5, -0.75, 4.);
        let size = vec3(0.3, 1.7, 0.62);
        let rgb = 0xff6945;
        for rot in [Quat::IDENTITY, Quat::from_euler(EulerRot::XYZ, 1.2, -0.7, 0.3)] {
            let mut plain = Batch::default();
            let mut textured = Batch::textured();
            plain.rotated(pos, size, rot, rgb);
            textured.rotated(pos, size, rot, rgb);
            let mut expected = Batch::textured();
            for (n, u, v) in FACES {
                let normal = rot * n.as_vec3();
                let points = CORNERS.map(|(i, j)| pos + rot * (size * (n + u * i + v * j).as_vec3() * 0.5));
                let light = 0.84 + 0.14 * normal.y + 0.08 * normal.z;
                expected.quad(points, normal, [tint(rgb, light); 4], 0);
            }
            assert_eq!(textured.uvs, expected.uvs);
            assert!(plain.uvs.is_none());
            for batch in [plain, textured] {
                assert_eq!(batch.positions, expected.positions);
                assert_eq!(batch.normals, expected.normals);
                assert_eq!(batch.colors, expected.colors);
                assert_eq!(batch.indices, expected.indices);
            }
        }
    }

    #[test]
    fn interior_voxels_are_culled_and_normals_face_out() {
        let w = Terrain::new();
        let ([b, _], _, _) = chunk(&w, 6, 3);
        assert!(b.indices.len() < 64 * 9 * 36);
        assert!(b.indices.len() > 64 * 6);
        for triangle in b.indices.as_chunks::<3>().0 {
            let vertices = |i: usize| Vec3::from_array(b.positions[triangle[i] as usize]);
            let normal = Vec3::from_array(b.normals[triangle[0] as usize]);
            assert!((vertices(1) - vertices(0)).cross(vertices(2) - vertices(0)).dot(normal) > 0.);
        }
    }
}
