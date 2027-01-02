use super::*;

const LAKE: f32 = -15.;
const MAGMA: u32 = 0xff5012;
const CORE: u32 = 0xffda73;
// The drifting crust folds around small eddies. Warp a coarse flow field
// before adding the much finer fractures so the seams follow the same bends.
fn turbulence(p: Vec2) -> f32 {
    let ij = p.floor().as_ivec2();
    let f = p - p.floor();
    let s = f * f * (Vec2::splat(3.) - f * 2.);
    let n = (ij.x + 4096 + (ij.y + 4096) * 8192) as u32;
    let row = |k| sample(n + k).lerp(sample(n + k + 1), s.x);
    row(0).lerp(row(8192), s.y) * 2. - 1.
}

fn lake(mesh: &mut Batch) {
    // Split at the axes for 16-bit indices. Shared boundary samples are
    // identical, including the displacement of the surface.
    const W: u16 = 241;
    const H: u16 = 203;
    let colors = [0x211c28, 0x4b2831, 0x9c261d, 0xf63807, 0xff740a, 0xffbe36, 0xfff1a4]
        .map(|rgb| Vec4::from(tint(rgb, 1.)));
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            let vertices = (0..W * H).map(|k| {
                let x = k % W;
                let z = k / W;
                let uv = vec2(x as f32 / (W - 1) as f32, z as f32 / (H - 1) as f32);
                let p = uv * (Vec2::splat(0.7) + uv * 0.3) * vec2(sx * 215., sz * 191.);
                let bend = vec2(turbulence(p * 0.052), turbulence(p * 0.047 + 16.)) * 6.;
                let q = p + bend + vec2(turbulence(p * 0.21), turbulence(p * 0.19 + 21.)) * 1.5;
                let current = turbulence(q * vec2(0.044, 0.109));
                let grain = turbulence(p * 0.92);
                let shear = turbulence(q * vec2(0.10, 0.25)) + 0.13 * grain;
                let crack = (1. - shear.abs() * 5.).max(0.);
                let fold = (1. - (current + shear * 0.21).abs() * 3.2).max(0.);
                let melt = turbulence(p * 0.034 + 170.);
                // Ash and cooled fragments accumulate along the rock margins.
                // Keep narrow incandescent seams running through the raft.
                let bank = (p.abs() - vec2(61., 0.)).length() - 38.;
                let shore = (1. - (p / vec2(166., 114.)).length()) * 120.;
                let crust = (1. - (shore.min(bank) + 3. * grain + 5. * current) / 13.).clamp(0., 1.);
                let heat = (1.5 + 1.7 * melt + 0.67 * grain + 2.2 * crack + 2.65 * fold
                    - crust * (1.7 - 0.9 * crack))
                    .clamp(0., 5.999);
                let j = heat as usize;
                let color = colors[j].lerp(colors[j + 1], heat.fract());
                let lift = 0.11 + (6. - heat) * (0.082 + grain * 0.055) + 0.15 * current;
                (vec3(p.x, LAKE + lift, p.y), color.to_array())
            });
            let indices = (0..H - 1).flat_map(|z| {
                (0..W - 1).flat_map(move |x| {
                    let a = z * W + x;
                    let b = a + W;
                    if sx == sz { [a, b, a + 1, b, b + 1, a + 1] } else { [a, a + 1, b, b, a + 1, b + 1] }
                })
            });
            mesh.unlit_mesh(vertices, indices);
        }
    }
}

fn column(mesh: &mut Batch, pos: Vec3, radius: f32, height: f32, seed: u32) {
    let light = 0.58 + 0.45 * sample(seed + 233);
    let corner = |i: u32| {
        let n = seed * 7 + i % 6;
        let a = TAU * (i % 6) as f32 / 6. + 0.34 * sample(seed) + 0.13 * sample(n + 51);
        let d = vec3(a.cos(), 0., a.sin()) * radius * (0.87 + sample(n) * 0.25);
        let top = height - (height * 0.15).min(1.7) * sample(n + 80);
        [
            pos + d * 1.35 - Vec3::Y * 0.45,
            pos + d * 1.12 + Vec3::Y * (0.15 * top).min(1.75),
            pos + d * (0.88 + sample(n + 6) * 0.21) + Vec3::Y * top * 0.83,
            pos + d * 0.86 + Vec3::Y * top,
        ]
    };
    for i in 0..6 {
        let a = corner(i);
        let b = corner(i + 1);
        let k = light * (0.48 + 0.65 * sample(seed + i));
        let shades = [tint(0xff9a22, 1.), tint(0xc03c13, k), tint(0x2d2330, k), tint(0x5b3e40, k)];
        for j in 0..3 {
            mesh.quad(
                [a[j], a[j + 1], b[j + 1], b[j]],
                Vec3::Y,
                [shades[j], shades[j + 1], shades[j + 1], shades[j]],
                0,
            );
        }
        let center = pos + Vec3::Y * height;
        mesh.quad([center, b[3], a[3], center], Vec3::Y, [tint(0x60444a, k); 4], 0);
    }
}

// The wall and roof share a ring at the spring of the vault.
const SECTORS: usize = 768;
const ROWS: usize = 81;
const ARCH: usize = 36;
const SPAN: Vec2 = vec2(191., 167.);

fn roof(p: Vec2) -> f32 {
    let r = (p / SPAN).length().min(1.);
    105. + (1. - r * r).sqrt() * 76.
        + 13. * turbulence(p * 0.026)
        + 6. * turbulence(p * 0.071)
        + 2.4 * turbulence(p * 0.21)
}

fn shell(i: usize, j: usize) -> Vec3 {
    let angle = TAU * (i % SECTORS) as f32 / SECTORS as f32;
    let edge = vec2(angle.cos(), angle.sin()) * SPAN;
    if j >= ARCH {
        let p = edge * ((j - ARCH) as f32 / (ROWS - 1 - ARCH) as f32 * PI * 0.5).cos().max(0.);
        return vec3(p.x, roof(p), p.y);
    }
    let t = j as f32 / ARCH as f32;
    let uv = edge + vec2(t * 15., t * 21.);
    let flute = 17. * turbulence(uv * 0.035) + 7. * turbulence(uv * 0.121) + 3. * turbulence(uv * 0.31);
    let strata = turbulence(vec2(7. * angle.sin() + angle.cos() * 6., t * 7.));
    let ravine = turbulence(edge * 0.018 + vec2(t * 2., 0.)).abs();
    let ledge = turbulence(edge * 0.085 + vec2(0., t * 17.));

    let relief = (flute + 11. * strata + 11. - 33. * (1. - t).powi(5)
        + (ledge * 6. - 31. * ravine) * (t * 5.).min(1.))
        * (1. - t.powi(4));
    let p = edge + edge.normalize() * relief;
    let y = (LAKE - 5.).lerp(roof(edge), t) + 2. * strata;
    vec3(p.x, y, p.y)
}

fn cavern(stone: &mut Batch) {
    let points: Vec<_> = (0..SECTORS).flat_map(|i| (0..ROWS).map(move |j| shell(i, j))).collect();
    let at = |i: usize, j: usize| points[i % SECTORS * ROWS + j];
    let vertices = (0..SECTORS).flat_map(|i| {
        (0..ROWS).map(move |j| {
            let p = at(i, j);
            let across = at(i + 1, j) - at(i + SECTORS - 1, j);
            let up = at(i, (j + 1).min(ROWS - 1)) - at(i, j.saturating_sub(1));
            let n = across.cross(up).normalize_or_zero();
            let reflected = n.dot((vec3(0., LAKE, 0.) - p).normalize()).max(0.);
            let grain = sample((i * ROWS + j) as u32);
            let patch = turbulence(p.xz() * 0.03 + vec2(0.01, 0.036) * p.y);
            let grit = turbulence(p.xz() * 0.13 + vec2(0.1, -0.06) * p.y);
            let rust = (0.34 + 0.63 * patch + 0.21 * grit).clamp(0., 1.);
            let k = (0.19 + 0.72 * reflected + 0.36 * grain + 0.34 * n.x - 0.42 * n.y).max(0.14);
            let basalt = Vec4::from(tint(0x302339, k)).lerp(tint(0x98403c, k).into(), rust);
            let heat = (-(p.y - LAKE).max(0.) / 15.).exp();
            let fissure = (1. - (patch + grit * 0.16).abs() * 13.).max(0.).powi(2)
                * (turbulence(p.xz() * 0.055 + vec2(0., p.y * 0.014)) - 0.12).max(0.);
            let color = basalt.lerp(tint(0xff490e, 1.).into(), (0.76 * heat + fissure).min(1.));
            (p, color.to_array())
        })
    });
    let indices = (0..SECTORS).flat_map(|i| {
        (0..ROWS - 1).flat_map(move |j| {
            let a = (i * ROWS + j) as u16;
            let b = (((i + 1) % SECTORS) * ROWS + j) as u16;
            [a, b, a + 1, b, b + 1, a + 1]
        })
    });
    stone.unlit_mesh(vertices, indices);
    for i in 0..SECTORS {
        let p = at(i, 1).with_y(LAKE);
        if sample(i as u32 + 357) > 0.66 {
            for j in 0..3 {
                let key = i as u32 * 7 + j;
                let foot = p - p.with_y(0.).normalize() * j as f32 * 4.;
                column(
                    stone,
                    foot,
                    2. + sample(key + 41) * 4.,
                    (9. + sample(key) * 39.) / (1. + j as f32 * 1.4),
                    key,
                );
            }
        }
    }
    // Clusters of broken basalt jut from the sides of the chimney.
    for i in 0..145 {
        let seed = 39117 + i * 131;
        let p = at((i as usize * 317) % SECTORS, 6 + (sample(seed) * 27.) as usize);
        let width = 3. + sample(seed + 1).powi(2) * 13.;
        let outward = p.with_y(0.).normalize();
        let yaw = Quat::from_rotation_y(outward.x.atan2(outward.z));
        for j in 0..9 {
            let k = seed + 3 * j;
            // Embed the rear of each fractured slab in the wall.
            let offset = vec3(sample(k) - 0.5, sample(k + 1) - 0.5, 0.);
            let size = width * (1.1 - offset.length());
            let q = yaw * Quat::from_rotation_z(sample(seed + 81) * 0.84 - 0.42);
            stone.rotated(
                p + q * offset * width + outward * (width * 0.57 + sample(k + 2) * 2.),
                vec3(size, 2.4 * size, width * 2.35),
                q,
                [0x41273a, 0x542b39, 0x743338, 0x392136][(k % 4) as usize],
            );
        }
    }
    for i in 0..570 {
        let key = 8192 + i * 11;
        let a = TAU * sample(key);
        let p = vec2(a.cos(), a.sin()) * SPAN * (0.94 * sample(key + 1).sqrt());
        let length = 6. + sample(key + 2).powi(3) * 43.;
        stalactite(stone, p, length, key, false);
    }
}

// Staggered basalt ribs converge on a single hanging tip.
fn stalactite(stone: &mut Batch, p: Vec2, length: f32, seed: u32, hot: bool) -> Vec3 {
    let top = vec3(p.x, roof(p), p.y);
    let tip = top - Vec3::Y * length;
    let radius = length * 0.19;
    let rib = |i: u32| {
        let k = seed + i % 9;
        let a = TAU * (i % 9) as f32 / 9.;
        let d = vec3(a.cos(), 0., a.sin()) * radius * (0.7 + 0.6 * sample(k));
        [
            top + d * 1.45 + Vec3::Y * 16.,
            top + d - Vec3::Y * length * 0.17,
            tip + d * 0.29 + Vec3::Y * length * (0.17 + 0.16 * sample(k + 13)),
            tip,
        ]
    };
    for i in 0..9 {
        let a = rib(i);
        let b = rib(i + 1);
        let k = 0.36 + sample(i + seed) * 0.68;
        let c = [
            tint(0x302437, k),
            tint(0x523142, k),
            tint(if hot { 0xb43916 } else { 0x8c4039 }, k),
            tint(if hot { CORE } else { 0xe46c3e }, k),
        ];
        for j in 0..3 {
            stone.quad([b[j], b[j + 1], a[j + 1], a[j]], Vec3::Y, [c[j], c[j + 1], c[j + 1], c[j]], 0);
        }
    }
    tip
}

// All molten streams fall outside the rectangular build area.
const VENTS: [(f32, f32, f32); 14] = [
    (-109., -64., 2.1),
    (-81., -57., 0.38),
    (-34., -83., 1.35),
    (-29., -86., 0.5),
    (12., -54., 0.29),
    (69., -69., 0.7),
    (109., -68., 1.6),
    (136., 16., 0.44),
    (67., 59., 0.36),
    (16., 95., 1.9),
    (-42., 55., 0.43),
    (-84., 73., 1.3),
    (-136., -13., 1.1),
    (-133., 21., 0.38),
];

fn vent(i: usize) -> (Vec2, f32, f32) {
    let (x, z, r) = VENTS[i];
    (vec2(x, z), 31. + sample(409 + i as u32) * 32., r)
}

pub(super) fn drips(mesh: &mut Batch, time: f32) {
    for i in 0..VENTS.len() {
        let (p, len, r) = vent(i);
        let top = roof(p) - len;
        let seed = i as u32 * 157;
        let flow = r > 0.65;
        for j in 0..if flow { 18 } else { 5 } {
            let phase = (time * (0.21 + 0.08 * sample(seed)) + sample(seed + j + 13)).fract();
            let y = top - (top - LAKE) * phase * phase;
            let w = (0.24 + 0.29 * sample(seed + j + 1)) * r.max(0.9);
            let a = TAU * sample(seed + j + 24);
            let d = vec2(a.cos(), a.sin()) * r * if flow { 0.92 } else { 0.37 };
            let pos = vec3(p.x + d.x, y, p.y + d.y);
            mesh.cube(
                pos,
                vec3(w, w + phase * if flow { 5. } else { 3.2 }, w),
                if j % 3 == 0 { CORE } else { MAGMA },
            );
        }
        for j in 0..12 {
            let t = (time * (0.77 + sample(seed + j)) + sample(seed + j + 127)).fract();
            let a = j as f32 * 2.4;
            let d = (r + 3.) * t;
            mesh.cube(
                vec3(p.x + d * a.cos(), LAKE + 0.6 + 12. * t * (1. - t) * r, p.y + d * a.sin()),
                Vec3::splat(0.35 * (1. - t)),
                CORE,
            );
        }
    }
}

fn falls(stone: &mut Batch) {
    for i in 0..VENTS.len() {
        let (p, len, r) = vent(i);
        let tip = stalactite(stone, p, len, 1901 + i as u32 * 71, true);
        if r <= 0.65 {
            continue;
        }
        // A broad lip narrows as the stream accelerates. Separate strands
        // spread again at the impact point.
        for k in 0..15 {
            let a = TAU * k as f32 / 15.;
            let dir = vec3(a.cos(), 0., a.sin());
            let tangent = dir.cross(Vec3::Y);
            let seed = i as u32 * 31 + k;
            let strand = |j: u32| {
                let t = j as f32 / 32.;
                let spread = 0.46 + 0.7 * (-t * 9.).exp() + 0.48 * t.powi(6);
                let separation = sample(seed) * t * 0.88;
                let drift = 0.14 * (t * 12. + a).sin() + 0.19 * sample(seed * 53 + j);
                let center = tip.with_y((tip.y + 5.).lerp(LAKE, t)) + dir * r * (spread + separation + drift);
                let half = tangent * r * (0.17 + 0.21 * spread + 0.1 * sample(seed + j));
                let heat = (0.17 + 0.62 * sample(seed + 9) + 0.23 * sample(seed * 32 + j)).min(1.);
                let color = Vec4::from(tint(0xee2408, 1.)).lerp(tint(CORE, 1.).into(), heat.powi(3));
                (center - half, center + half, color.to_array())
            };
            for j in 0..32 {
                let (a, b, c) = strand(j);
                let (d, e, f) = strand(j + 1);
                stone.quad([a, b, e, d], dir, [c, c, f, f], 0);
            }
        }
        stone.cube(tip.with_y((tip.y + LAKE) * 0.5), vec3(r, tip.y - LAKE, r), MAGMA);
    }
}

pub(super) fn landscape(stone: &mut Batch) {
    lake(stone);
    cavern(stone);
    falls(stone);
    // Foundations taper into talus at the waterline, below the build floor.
    for side in [-1., 1.] {
        let center = vec3(side * 61., LAKE, 0.);
        column(stone, center, 31., 14.96, 32);
        for j in 0..92 {
            let a = TAU * j as f32 / 92.;
            let dir = vec3(a.cos(), 0., a.sin());
            let radius = 30. + sample(j) * 2.;
            column(stone, center + dir * radius, 4.7, 14.94 - sample(j + 105) * 0.41, j + 97);
            let fan = 0.5 + 0.5 * turbulence(dir.xz() * 2.);
            column(stone, center + dir * (radius + 4. + 3. * fan), 3.8, 3. + 9. * sample(j + 203), j + 551);
            // Fans of clinker diminish in size as they enter the lake.
            for k in 0..4 {
                let key = 12000 + j * 13 + k;
                let offset = dir * (radius + 7. + (2. + fan * 7.) * sample(key))
                    + dir.cross(Vec3::Y) * sample(key + 1) * 2.;
                let size = 0.46 + sample(key + 2).powi(2) * 2.35;
                column(stone, center + offset, size, 0.65 + size * (0.5 + sample(key + 3)), key);
            }
        }
    }
    // Broken basalt shelves, with low skerries beneath the bridge lanes.
    for (i, (x, z, height)) in [
        (-92., -74., 34.),
        (-48., -100., 17.),
        (44., -97., 27.),
        (96., -81., 44.),
        (-114., 73., 25.),
        (-56., 87., 48.),
        (37., 92., 31.),
        (92., 69., 13.),
        (-147., 7., 38.),
        (147., -22., 25.),
        (-16., 18., 7.),
        (11., -21., 6.),
        (4., 4., 3.),
    ]
    .into_iter()
    .enumerate()
    {
        let origin = vec3(x, LAKE, z);
        let scale = if height < 10. { 0.45 } else { 1. };
        for j in 0..26 {
            let seed = i as u32 * 31 + j;
            let t = (j as f32 / 26.).sqrt();
            let q = Quat::from_rotation_y(j as f32 * 2.4);
            let foot = origin + q * Vec3::X * (t * 18. * scale);
            let h = height * (1. - t * 0.85) * (0.56 + 0.44 * sample(seed));
            let w = (5. + 5. * sample(seed + 47)) * scale;
            column(stone, foot, w * 0.63, h, seed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cave_encloses_the_arena_and_drops_clear_the_edges() {
        let bounds = Caldera.bounds().as_vec3();
        for i in 0..SECTORS {
            assert_eq!(shell(i, ROWS - 1), shell(0, ROWS - 1));
            assert!(shell(i, 0).y < LAKE);
            assert!(shell(i, ARCH).y > bounds.y);
        }
        for (x, z, r) in VENTS {
            let margin = 3. + r;
            assert!(x.abs() > bounds.x + margin || z.abs() > bounds.z + margin);
        }
    }
}
