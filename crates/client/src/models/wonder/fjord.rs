use super::*;

const TIDE: f32 = -13.;

const GLOW: u32 = 0x2dfffe;
const SNOW: u32 = 0xd4fcff;

fn mix(a: u32, b: u32, f: f32) -> [f32; 4] {
    Vec4::from(tint(a, 1.)).lerp(tint(b, 1.).into(), f.clamp(0., 1.)).to_array()
}

// The three ice sheets recede around the same sheltered inlet.
fn coast(a: f32, layer: usize) -> f32 {
    let (z, x) = a.sin_cos();
    let (rx, rz) = [(144., 83.), (189., 132.), (253., 194.)][layer];
    let radius = ((x / rx).powi(4) + (z / rz).powi(4)).powf(-0.25);
    let phase = layer as f32 * 2.24;
    let bay = 6. * (a * 5. + phase).sin() + 4. * (a * 11. - phase).cos() + 2. * (a * 24.).sin();
    let inlet = [49., 30., 8.][layer] * (z * 0.91 - x * 0.415).max(0.).powi(5);
    radius + bay + inlet
}

// Continuous noise in world space keeps seams closed where a flow wraps around the inlet.
fn drift(x: f32, z: f32) -> f32 {
    let smooth = |t: f32| t * t * (3. - 2. * t);
    let u = smooth(x - x.floor());
    let v = smooth(z - z.floor());
    let key = (x.floor() as i32 + 4096) as u32 + 8192 * ((z.floor() as i32 + 4096) as u32);
    let row = |i| sample(i) * (1. - u) + sample(i + 1) * u;
    row(key) * (1. - v) + row(key + 8192) * v - 0.5
}

fn glacier(mesh: &mut Batch, mist: &mut Batch, layer: usize) {
    // Sample the calving face almost vertically, then follow the ice uphill.
    // The outer sheet is broken up by rock spurs between the tributaries.
    let (count, front, rows, rise, depth, air) =
        [(2688, 30, 76, 21., 58., 0.008), (1536, 16, 56, 39., 82., 0.053), (1152, 9, 48, 66., 120., 0.105)]
            [layer];
    let section = |i: usize| {
        let a = TAU * (i % count) as f32 / count as f32;
        let dir = vec3(a.cos(), 0., a.sin());
        let foot = coast(a, layer);
        let x = dir.x * foot;
        let z = dir.z * foot;
        let broad = drift(x * 0.037, z * 0.037);
        let valley = drift(x * 0.013, z * 0.013);
        let spur = ((broad * 0.43 + valley + 0.07) * 3.1).clamp(0., 1.);
        let h = rise * (0.62 + 0.45 * broad + 0.35 * valley);
        let face = 3.7 * drift(x * 0.18, z * 0.18) + 1.4 * drift(x * 0.55, z * 0.55);
        let edge = foot + face + 6. * broad;
        (0..=rows)
            .map(|j| {
                let s = (j as f32 / front as f32).min(1.);
                let t = (j as f32 - front as f32).max(0.) / (rows - front) as f32;
                let d = t * depth;
                let u = x + dir.x * d;
                let v = z + dir.z * d;
                let warp = drift(u * 0.12, v * 0.12);
                let grit = drift(u * 0.73 + s * 2., v * 0.73 - s * 2.);
                let grain = sample((i % count * 157 + j) as u32) - 0.5;
                // Shear opens long fissures in the face. Transverse fractures
                // bend downstream around the faster central flow.
                let shear = drift(
                    0.26 * x + dir.x * (d * 0.06 + s * 0.53) + warp * 0.18,
                    0.26 * z + dir.z * (d * 0.06 + s * 0.53),
                );
                let split = (1. - (shear + grit * 0.055).abs() * 11.).max(0.).powi(2);
                let band = (d * 0.38 + 2.8 * broad + warp * 1.6 + grit * 0.37).sin();
                let transverse = (1. - band.abs() * 4.6).max(0.) * t.min(0.12) * 8.;
                let breakup = [1., 0.43, 0.12][layer] * (1. - 0.8 * t);
                let crack = (split + transverse).min(1.) * breakup;
                let jag = warp * 0.21 + grit * 0.073 + grain * 0.03;
                let ridge = if layer == 2 {
                    spur * t.sqrt() * (0.78 + warp * 0.21 + 0.36 * drift(u * 0.047, v * 0.047))
                } else {
                    0.
                };
                let y = -2.5 * (1. - s)
                    + h * s * (0.97 + (jag + 0.09 * face) * breakup - 0.35 * crack * s * s)
                    + rise * (t * (0.58 + broad * 0.34) + ridge + drift(u * 0.065, v * 0.065) * t * 0.12);
                let radial = edge + d + 2.7 * (s - 1.) + grit * 0.71 + grain * 0.22 + split * 4.1 * breakup
                    - 2.8 * (1. - s).powi(5)
                    + 0.45 * (s * 6. + broad * 8.).sin()
                    + warp * 1.5;
                let p = dir * radial + Vec3::Y * (TIDE + y);
                (p, crack, grit + grain * 0.44, ridge, s)
            })
            .collect::<Vec<_>>()
    };
    let mut prev = section(count - 1);
    let mut here = section(0);
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for i in 0..=count {
        let next = section(i + 1);
        let base = vertices.len() as u16;
        for j in 0..=rows {
            let (p, crack, grain, ridge, s) = here[j];
            let across = next[j].0 - prev[j].0;
            let along = here[(j + 1).min(rows)].0 - here[j.saturating_sub(1)].0;
            let n = across.cross(along).normalize_or_zero();
            let snow = ((n.y - 0.18) * 1.48 + grain * 0.46 + (s - 1.) * 1.5 - crack * 0.86).clamp(0., 1.);
            let ripple =
                (p.y * (2.1 + 0.55 * (p.x * 0.19).sin()) + 0.21 * p.x + 0.13 * p.z + grain * 1.7).sin();
            let bed = (s * 0.49 + 0.30 + grain * 0.39 + ripple * 0.048 - crack * 0.85).clamp(0., 1.);
            let ice = Vec4::from(mix(0x07355e, 0x96edfd, bed));
            let rock = ((ridge - 0.095) * 6. + grain * 0.48).clamp(0., 1.);
            let surface = ice
                .lerp(tint(0x89b4d5, 1.).into(), rock)
                .lerp(tint(0xf6fbff, 1.).into(), snow * (1. - rock * 0.43));
            let occlusion = (1. - 0.74 * crack) * (0.66 + 0.34 * s);
            let color = crate::models::sky::fjord_light(surface, n, grain) * occlusion;
            let fog = air * (1. - 0.8 * s);
            vertices.push((p, color.lerp(tint(0xafcce5, 1.).into(), fog).with_w(1.).to_array()));
            if base > 0 && j > 0 {
                let b = base + j as u16;
                let a = b - (rows + 1) as u16;
                indices.extend([a - 1, b - 1, a, a, b - 1, b]);
            }
        }
        // Keep local indices within u16 and share the boundary column between strips.
        if i == count || vertices.len() + rows + 1 > u16::MAX as usize {
            let last = vertices.len() - rows - 1;
            mesh.unlit_mesh(vertices.iter().copied(), indices.drain(..));
            vertices.drain(..last);
        }
        if layer == 0 && i % 4 == 0 {
            let seed = i as u32 * 37;
            let out = here[0].0.with_y(0.).normalize();
            let pos = here[4].0.with_y(TIDE) - out * (1. + 10. * sample(seed));
            let size = 0.25 + 3.1 * sample(seed + 1).powi(3);
            floe(mesh, pos, size, seed + 7);
            if size > 2.4 {
                for k in 0..4 {
                    let at =
                        pos + vec3(sample(seed + k + 35) - 0.5, 0., sample(seed + k + 50) - 0.5) * size * 2.;
                    berg(mesh, at, size, seed + k * 79);
                }
            }
        }
        if layer > 0 && i % 89 == 0 {
            haze(mist, here[front / 2].0, 52., 14., 0xc3e6fb);
        }
        prev = here;
        here = next;
    }
}

// Fractured pieces of the glacier nose. A tilted snow cap shares the upper
// contour with the blue faces so the top stays closed even at water level.
fn berg(mesh: &mut Batch, pos: Vec3, size: f32, seed: u32) {
    let high = pos + Vec3::Y * size * (0.29 + sample(seed + 3) * 0.72);
    let edge = |i: u32| {
        let k = i % 9;
        let a = TAU * (k as f32 + 0.38 * sample(seed + k)) / 9.;
        let ray = vec3(a.cos(), 0., -a.sin()) * size * (0.44 + sample(seed + k + 17) * 0.49);
        let rim = high
            + ray * (0.31 + sample(seed + k + 31) * 0.44)
            + Vec3::Y * size * (0.23 * a.sin() + 0.16 * sample(seed + k + 91));
        [pos + ray - Vec3::Y * 0.41, pos + ray * 0.88 + Vec3::Y * 0.13, rim - Vec3::Y * 0.15, rim]
    };
    for i in 0..9 {
        let a = edge(i);
        let b = edge(i + 1);
        let colors = [0x23577a, 0x458cac, 0x9ecbd9, 0xe4f6ff];
        for j in 0..3 {
            let n = (b[j] - a[j]).cross(a[j + 1] - a[j]).normalize_or_zero();
            let l = 0.63 + 0.23 * n.y - 0.18 * n.x;
            let c = tint(colors[j], l);
            let d = tint(colors[j + 1], l);
            mesh.quad([a[j], b[j], b[j + 1], a[j + 1]], n, [c, c, d, d], 0);
        }
        let snow = tint(0xe4f6ff, 0.82 + 0.14 * sample(seed + i));
        mesh.quad([a[3], b[3], high, high], Vec3::Y, [snow; 4], 0);
    }
}

fn water(mesh: &mut Batch) {
    // Stretch the outer cells beyond the sky sphere. Match the atmospheric
    // tint at the foot of the distant relief where the two meshes intersect.
    const N: u16 = 249;
    let axis = |n: u16| {
        let t = (n as f32 - 124.) / 124.;
        174. * t + 430. * t.powi(15)
    };
    let vertices = (0..N * N).map(|i| {
        let x = axis(i % N);
        let z = axis(i / N);
        let v = vec3(x, TIDE, z);
        let shore = (1. - (coast(z.atan2(x), 0) - v.xz().length()).abs() / 31.).max(0.);
        let wave = (1.47 * z + 0.38 * x + 2.7 * (x * 0.31 + z * 0.75).sin()).cos();
        let k = 0.18 + 0.11 * wave + 0.14 * sample(i.into()) + 0.52 * shore;
        let sea = Vec4::from(mix(0x071932, 0x4295a7, k * k));
        let fog = ((v.xz().length() - 96.) / 115.).clamp(0., 1.);
        (v, sea.lerp(tint(0x387bbe, 1.).into(), fog * fog).to_array())
    });
    let indices = (0..N - 1).flat_map(|j| {
        (0..N - 1).flat_map(move |i| {
            let a = j * N + i;
            [a, a + N, a + 1, a + 1, a + N, a + N + 1]
        })
    });
    mesh.unlit_mesh(vertices, indices);
}

// Angular fragments breaking away from larger plates. Keeping the facets
// low gives the surface a thin, fractured crust between the deeper leads.
fn floe(mesh: &mut Batch, pos: Vec3, r: f32, seed: u32) {
    let yaw = Quat::from_rotation_y(sample(seed) * TAU);
    let count = 4 + (sample(seed + 1) * 4.) as u32;
    let width = 0.27 + sample(seed + 2) * 0.63;
    let h = 0.1 + r * (0.034 + sample(seed + 3) * 0.085);
    let edge = |i: u32| {
        let i = i % count;
        let a = (i as f32 + 0.38 * sample(seed + 4 + i)) * TAU / count as f32;
        let offset = yaw * vec3(a.cos(), 0., -a.sin() * width) * r * (0.62 + 0.5 * sample(seed + 12 + i));
        pos + offset + Vec3::Y * h * (1. + 0.49 * a.cos())
    };
    let peak = pos + Vec3::Y * h;
    let top = mix(0x578be5, 0xe2ffff, sample(seed + 22));
    let mut a = edge(0);
    for i in 1..=count {
        let b = edge(i);
        let base = |p: Vec3| pos + (p - pos) * 1.12 - Vec3::Y * (2. * h + 0.14);
        let wall = tint(0x18cee7, 0.34 + 0.55 * sample(seed + 24 + i));
        let deep = tint(0x12438d, 1.);
        mesh.quad([base(a), base(b), b, a], Vec3::Y, [deep, deep, wall, wall], 0);
        mesh.quad([a, b, peak, peak], Vec3::Y, [top, top, tint(SNOW, 0.87), tint(SNOW, 0.87)], 0);
        a = b;
    }
}

fn moraine(mesh: &mut Batch, side: f32, seed: u32) {
    // Match the broad footprint and the narrower channel mouths. Keep the
    // slumped outer boulders low so the river outlets remain unobstructed.
    let center = vec3(side * 54., -0.12, 0.);
    let edge = |i: u32| {
        let i = i % 112;
        let n = seed + i * 7;
        let a = TAU * i as f32 / 112.;
        let round = |v: f32| v.signum() * v.abs().powf(0.47);
        let x = round(a.cos());
        let z = round(-a.sin());
        let rim = vec3(x * 25.7, 0., z * (30. + side * x * 2.4));
        let out = vec3(x, 0., z).normalize();
        let base = center + rim;
        let ledge = 0.6 + 2.2 * sample(n);
        [
            base + out * (ledge * 2.6 + 1.) - Vec3::Y * 15.,
            base + out * (ledge * 1.7 + 0.5) - Vec3::Y * (11.4 + sample(n + 1)),
            base + out * (ledge * 1.5) - Vec3::Y * (8. + 2.7 * sample(n + 2)),
            base + out * ledge - Vec3::Y * (6. + sample(n + 3)),
            base + out * (ledge * 0.45) - Vec3::Y * (3.4 + 1.5 * sample(n + 4)),
            base - out * sample(n + 5),
        ]
    };
    let mut left = edge(0);
    for i in 1..=112 {
        let right = edge(i);
        let cap = tint(0x161144, 1.);
        mesh.quad([left[5], right[5], center, center], Vec3::Y, [cap; 4], 0);
        for j in 0..5 {
            let [a, b, c, d] = [left[j], right[j], right[j + 1], left[j + 1]];
            let normal = (b - a).cross(d - a).normalize();
            let k = 0.59 + 0.38 * normal.y - 0.17 * normal.x + 0.19 * sample(seed + i);
            let strata = [0x123450, 0x477f97, 0x2d4863, 0x1e3554, 0x192949, 0x101833];
            let bottom = tint(strata[j], k);
            let top = tint(strata[j + 1], k);
            mesh.quad([a, b, c, d], normal, [bottom, bottom, top, top], 0);
        }
        if sample(i + seed) > 0.34 {
            let at = left[1].lerp(right[1], 0.5);
            let offset = (at - center).with_y(0.).normalize();
            let r = 0.7 + 2.4 * sample(i + seed + 324);
            let base = at.with_y(TIDE) + offset * r;
            let turn = Quat::from_rotation_y(i as f32 * 0.83) * Quat::from_rotation_x(0.23);
            mesh.rotated(base, vec3(2.2, 1.5, 1.7) * r, turn, 0x283c55);
            mesh.rotated(base + turn * Vec3::Y * 0.76 * r, vec3(2.1, 0.15, 1.6) * r, turn, 0x96cde2);
        }
        left = right;
    }
}

fn plunge_pool(mesh: &mut Batch, pos: Vec3) {
    for i in 0..91 {
        let a = TAU * sample(i + 15);
        let r = sample(i + 124);
        let offset = vec3(a.cos() * 4.7, 0., a.sin() * 7.3) * r;
        let center = pos + offset;
        let foam = tint(if r < 0.6 { SNOW } else { GLOW }, 0.36 + 0.64 * sample(i + 86));
        let axis = vec3(-a.sin(), 0., a.cos()) * (0.25 + 1.15 * sample(i + 37));
        let cross = Vec3::Y.cross(axis) * (0.32 - 0.21 * r);
        mesh.quad([center + axis, center + cross, center - axis, center - cross], Vec3::Y, [foam; 4], 0);
        if r < 0.63 {
            let at = center + Vec3::Y * (0.12 + 2.4 * sample(i + 252).powi(2));
            mesh.cube(at, Vec3::splat(0.06 + 0.25 * sample(i + 57)), SNOW);
        }
    }
}

pub(super) fn landscape(stone: &mut Batch, mist: &mut Batch) {
    water(stone);
    for layer in 0..3 {
        glacier(stone, mist, layer);
    }
    moraine(stone, 1., 725);
    moraine(stone, -1., 1800);
    for x in [-26., 26.] {
        for z in [-16.5, 16.5] {
            plunge_pool(stone, vec3(x, TIDE + 0.09, z));
        }
    }

    for i in 0..86 {
        let seed = 12000 + i * 547;
        let a = sample(seed) * TAU;
        let distance = (coast(a, 0) - 6.) * (1. - sample(seed + 1).powi(2));
        let (x, z) = (a.cos() * distance, a.sin() * distance);
        let r = 1.4 + 10. * sample(seed + 2).powi(2);
        let pos = vec3(x, TIDE, z);
        floe(stone, pos, r, seed + 3);
        for j in 0..7 {
            let n = seed + 42 + j * 53;
            let a = sample(n) * TAU;
            let d = vec3(a.cos(), 0., a.sin()) * r * (0.8 + 1.53 * sample(n + 1));
            floe(stone, pos + d, 0.22 + r * 0.39 * sample(n + 2), n + 3);
        }
    }
    for i in 0..1250 {
        let x = 340. * (sample(i + 600) - 0.5);
        let z = 235. * (sample(i + 1700) - 0.5);
        let w = 0.3 + sample(i + 22) * 4.;
        let glint = tint(0x23ffe3, 0.03 + 0.27 * sample(i).powi(3));
        let p = vec3(x, TIDE + 0.04, z);
        let u = Vec3::X * w;
        let v = Vec3::Z * (0.035 + w * 0.04);
        stone.quad([p + u, p - v, p - u, p + v], Vec3::Y, [glint; 4], 0);
    }
}
