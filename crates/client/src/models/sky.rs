//! Camera-centred sky, drifting scenery and translucent cloud banks.
use super::{Batch, Part, tint};
use bevy::prelude::*;
use rift_arena::Arena::{self, *};
use std::f32::consts::{FRAC_PI_2, TAU};

fn radial(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}
pub(super) fn sample(i: u32) -> f32 {
    let n = i.wrapping_mul(0x9e3779b9);
    (n ^ (n >> 16)).wrapping_mul(0x85ebca6b) as f32 / u32::MAX as f32
}
fn fade(a: u32, b: u32, t: f32) -> [f32; 4] {
    Vec4::from(tint(a, 1.)).lerp(tint(b, 1.).into(), t.clamp(0., 1.)).to_array()
}

pub(super) const BREAKWATER_AZIMUTH: f32 = -1.42;
const BREAKWATER_SUN: (f32, f32, f32, u32) = (BREAKWATER_AZIMUTH, 0.125, 34., 0xfffcd3);
const SUMMIT_SUN: (f32, f32, f32, u32) = (-0.9, 0.39, 22., 0xffffdf);

pub fn breakwater_sun() -> Vec3 {
    (radial(BREAKWATER_SUN.0) + Vec3::Y * BREAKWATER_SUN.1).normalize()
}

pub fn summit_sun() -> Vec3 {
    (radial(SUMMIT_SUN.0) + Vec3::Y * SUMMIT_SUN.1).normalize()
}

pub fn build(arena: Arena, palette: [u32; 4]) -> (Mesh, Mesh) {
    let mut sky = Batch::default();
    let mut wind = Batch::default();
    let [deep, low, horizon, zenith] = palette;
    let (azimuth, elevation, radius, light) = match arena {
        Sunvault => (-0.42, 0.28, 27., 0xfff8bc),
        Breakwater => BREAKWATER_SUN,
        Crags => (-0.7, 0.48, 15., 0xffffdf),
        Fjord => (-0.52, 0.28, 16., 0xd5fcff),
        Caldera => return (sky.finish(), wind.finish()),
        Spires => (-0.56, 0.30, 55., 0xe9a6ff),
        Highlands => (-0.36, 0.28, 32., 0xffedc4),
        Summit => SUMMIT_SUN,
    };
    let sun = (radial(azimuth) + Vec3::Y * elevation).normalize();
    let night = matches!(arena, Fjord | Spires | Highlands);
    let mid = match arena {
        Breakwater => 0xa34670,
        Caldera => unreachable!(),
        Fjord => 0x223a85,
        Highlands => 0x663e80,
        Spires => 0x241857,
        Sunvault => 0x60b1ca,
        Crags => 0x56c6ce,
        Summit => 0x60b7f4,
    };
    let bands = [
        (-FRAC_PI_2, deep),
        (-0.74, deep),
        (-0.24, low),
        (-0.035, horizon),
        (0.035, horizon),
        (0.18, mid),
        (0.52, zenith),
        (FRAC_PI_2, zenith),
    ];
    // Evaluate the halo on a denser grid near the horizon.
    let mut levels = vec![-FRAC_PI_2, -0.74, -0.24];
    levels.extend((-6..=32).map(|i| i as f32 / 40.));
    levels.push(FRAC_PI_2);
    let vertex = |a: f32, h: f32| {
        let dir = radial(a) * h.cos() + Vec3::Y * h.sin();
        let k = bands.partition_point(|&(y, _)| y < h).max(1);
        let (y0, c0) = bands[k - 1];
        let (y1, c1) = bands[k];
        let mut c = Vec4::from(fade(c0, c1, (h - y0) / (y1 - y0)));
        let d = dir.distance(sun);
        c = c.lerp(tint(light, 1.).into(), (0.83 * (-6. * d).exp() + 0.16 * (-2.6 * d).exp()).min(1.));
        if arena == Breakwater {
            // A long red afterglow along the horizon, then a smaller golden
            // aureole. Keep the upper sky violet away from the rising sun.
            let across = radial(a).distance(radial(azimuth));
            let dawn = (-1.6 * across.powi(2) - 7. * (h - 0.11).powi(2)).exp();
            let rose = fade(0xff451c, 0xe63157, ((h - 0.09) * 3.8).clamp(0., 1.));
            c = c.lerp(rose.into(), dawn);
            c = c.lerp(tint(0xff9125, 1.).into(), (-7. * across.powi(2) - 31. * (h - 0.09).powi(2)).exp());
            c = c.lerp(tint(0xffdb62, 1.).into(), (-10. * (d - 0.11).max(0.)).exp());
        }
        (dir * 370., c.to_array())
    };
    let mut prev: Vec<_> = levels.iter().map(|&h| vertex(0., h)).collect();
    for i in 1..=192 {
        let a = TAU * i as f32 / 192.;
        let mut last = prev[0];
        for (k, &h) in levels.iter().enumerate() {
            let v = vertex(a, h);
            if k > 0 {
                let corners = [last, prev[k - 1], v, prev[k]];
                sky.quad(corners.map(|p| p.0), Vec3::Y, corners.map(|p| p.1), 0);
            }
            last = prev[k];
            prev[k] = v;
        }
    }
    if night || arena == Breakwater {
        for i in 1..=if arena == Spires { 2200 } else { 950 } {
            let a = TAU * sample(i);
            let y = sample(i + 3200) * if arena == Spires { 2. } else { 0.92 }
                + if arena == Spires { -1. } else { 0.08 };
            let dir = radial(a) * (1. - y * y).sqrt() + Vec3::Y * y;
            if arena == Breakwater && dir.distance(sun) < 0.85 {
                continue;
            }
            let size = 0.23 + sample(i + 7800).powi(5) * 0.82;
            let col = fade(0x7d94e9, 0xffffed, sample(i + 7200));
            let right = radial(a + FRAC_PI_2);
            let up = dir.cross(right);
            for (w, h) in [(1., 1.), (0.42, 3.), (2.4, 0.42)] {
                let pts = [(-w, -h), (w, -h), (w, h), (-w, h)]
                    .map(|(x, y)| dir * 349. + (right * x + up * y) * size);
                sky.quad(pts, -dir, [col; 4], 0);
                if i % 19 != 0 {
                    break;
                }
            }
        }
    }
    if arena == Breakwater {
        sea_horizon(&mut sky);
    }
    orb(&mut sky, arena, sun, radius, light);
    if arena == Spires {
        moons(&mut sky);
    } else if arena == Fjord {
        fjord_range(&mut sky);
    } else if arena != Breakwater {
        skyline(&mut sky, arena, deep);
    }
    match arena {
        Breakwater => {
            zeppelin(&mut wind, -0.86, 0.82, 195., 108.);
            zeppelin(&mut wind, 1.82, 0.67, 209., 128.);
        }
        Sunvault => {
            for (i, a) in [-0.86, 0.41, 1.82, 3.55].into_iter().enumerate() {
                zeppelin(&mut wind, a, if i % 2 == 0 { 1. } else { 0.65 }, 181., 55. + i as f32 * 6.);
            }
        }
        Highlands => lanterns(&mut wind),
        Spires => debris(&mut wind),
        _ => (),
    }
    if arena == Summit {
        islands(&mut wind);
    }
    (sky.finish(), wind.finish())
}

// Paint the visible hemisphere into the fixed sky mesh once, including the
// terminator and crater rims. Small satellites need only a few latitude bands.
fn planet(m: &mut Batch, dir: Vec3, radius: f32, dark: u32, light: u32, cratered: bool) {
    let right = dir.cross(Vec3::Y).normalize();
    let up = right.cross(dir);
    let steps = if cratered {
        64
    } else if radius > 20. {
        32
    } else {
        8
    };
    let vertex = |i: i32, j: i32| {
        let lat = FRAC_PI_2 * (2. * j as f32 / steps as f32 - 1.);
        let lon = FRAC_PI_2 * (2. * i as f32 / steps as f32 - 1.);
        let (x, y, z) = (lat.cos() * lon.sin(), lat.sin(), lat.cos() * lon.cos());
        let mut brightness = 0.22 + 0.68 * (-0.72 * x + 0.44 * y + 0.53 * z).max(-0.3);
        if cratered {
            for (cx, cy, r) in [
                (-0.4, 0.32, 0.24),
                (0.32, 0.52, 0.14),
                (0.12, -0.24, 0.29),
                (-0.58, -0.36, 0.12),
                (-0.24, -0.68, 0.09),
                (0.62, 0.02, 0.11),
                (-0.12, 0.7, 0.08),
                (-0.06, 0.13, 0.07),
            ] {
                let d = (x - cx).hypot(y - cy) / r;
                if d < 1. {
                    brightness += if d > 0.76 { 0.16 } else { -0.28 + (x - cx) * 0.18 / r };
                }
            }
        } else {
            let band = y * 24. + 2. * x + (x * 5. + y * 7.).sin();
            brightness += 0.09 * band.sin() + 0.035 * (band * 3.).cos();
        }
        let rim = (1. - z).powi(5);
        let color = fade(dark, light, brightness + rim * 0.35);
        (dir * 300. + (right * x + up * y) * radius, color)
    };
    let mut row: Vec<_> = (0..=steps).map(|i| vertex(i, 0)).collect();
    for j in 1..=steps {
        let mut left = vertex(0, j);
        for i in 1..=steps {
            let next = vertex(i, j);
            let k = i as usize;
            let quad = [row[k - 1], row[k], next, left];
            m.quad(quad.map(|v| v.0), -dir, quad.map(|v| v.1), 0);
            row[k - 1] = left;
            left = next;
        }
        row[steps as usize] = left;
    }
}

fn moons(m: &mut Batch) {
    let dir = (radial(0.55) + Vec3::Y * 0.32).normalize();
    planet(m, dir, 51., 0x182460, 0x87fff6, false);
    let right = dir.cross(Vec3::Y).normalize();
    let up = right.cross(dir);
    for (x, y, r) in [
        (-65., 12., 7.),
        (-43., 51., 4.),
        (20., 66., 10.),
        (65., 31., 6.),
        (74., -10., 3.),
        (45., -49., 8.),
        (-25., -60., 4.),
    ] {
        let moon = (dir * 300. + right * x + up * y).normalize();
        planet(m, moon, r, 0x502f75, 0xffe6bc, false);
    }
    planet(m, (radial(2.55) + Vec3::Y * 0.33).normalize(), 48., 0x453766, 0xffeddb, true);
    planet(m, (radial(-2.51) + Vec3::Y * 0.26).normalize(), 35., 0x771962, 0xffbc66, false);
}

// The last stretch of open sea follows the eye like the sky. Its upper
// edge stays at zero elevation even when looking down from a mast.
fn sea_horizon(mesh: &mut Batch) {
    const WIDTH: usize = 240;
    const ROWS: usize = 72;
    grid(mesh, WIDTH, ROWS, |i, j| {
        let angle = (i as f32 / WIDTH as f32 - 0.5) * 1.32;
        let t = j as f32 / (ROWS - 1) as f32;
        let dip = (1. - t).powi(2) * 0.42;
        let ray = radial(BREAKWATER_AZIMUTH + angle);
        let ripple = sample((j * WIDTH + i / 6) as u32);
        let warmth = (-10. * angle * angle).exp();
        let base = Vec4::from(fade(0x443f5a, 0xb97656, warmth * (0.25 + 0.48 * t + 0.16 * ripple)));
        let glint = (-angle.powi(2) / (0.021 + dip * 0.34).powi(2)).exp();
        let color = base.lerp(tint(0xffedac, 1.).into(), glint * (0.46 + 0.54 * ripple));
        ((ray - Vec3::Y * dip) * 340., color.to_array())
    });
}

fn orb(m: &mut Batch, arena: Arena, dir: Vec3, r: f32, light: u32) {
    let right = dir.cross(Vec3::Y).normalize();
    let up = right.cross(dir);
    let tilt = Quat::from_axis_angle(dir, if arena == Spires { 0.34 } else { 0. });
    let point = |x, y, d| dir * (300. + d) + tilt * (right * x + up * y);
    for row in -48..48 {
        let y = (row as f32 + 0.5) / 48.;
        let w = (1. - y * y).sqrt() * r;
        let paint = match arena {
            Spires => {
                fade(0x442486, 0xff9bb5, 0.46 + y * 0.5 + 0.11 * (y * 33.).sin() + 0.06 * (y * 67.).sin())
            }
            Breakwater => fade(0xff9a27, light, (0.72 + y * 0.65).min(1.)),
            _ => tint(light, 1.),
        };
        let strip = |l, h, d| {
            [
                point(l, (y - 0.011) * r, d),
                point(h, (y - 0.011) * r, d),
                point(h, (y + 0.011) * r, d),
                point(l, (y + 0.011) * r, d),
            ]
        };
        m.quad(strip(-w, w, 0.), -dir, [paint; 4], 0);
    }
    if arena == Spires {
        for (inner, outer, c) in
            [(1.26, 1.48, 0xb678e2), (1.5, 1.55, 0xffecdf), (1.62, 1.82, 0x7f68cf), (1.88, 1.91, 0xf7a7dd)]
        {
            let ring = |i: f32, k| {
                let a = i * TAU / 128.;
                point(a.cos() * r * k, a.sin() * r * k * 0.16, a.sin() * r * k * 0.33)
            };
            for i in 0..128 {
                let a = i as f32;
                m.quad(
                    [ring(a, inner), ring(a, outer), ring(a + 1., outer), ring(a + 1., inner)],
                    -dir,
                    [tint(c, 1.); 4],
                    0,
                );
            }
        }
    }
}

// Keep indices local to each strip and share the boundary column.
fn grid(
    mesh: &mut Batch,
    columns: usize,
    rows: usize,
    vertex: impl Fn(usize, usize) -> (Vec3, [f32; 4]) + Copy,
) {
    let width = u16::MAX as usize / rows - 1;
    for start in (0..columns).step_by(width) {
        let count = width.min(columns - start);
        let vertices = (start..=start + count).flat_map(|i| (0..rows).map(move |j| vertex(i, j)));
        let indices = (0..count).flat_map(|i| {
            (0..rows - 1).flat_map(move |j| {
                let a = (i * rows + j) as u16;
                let b = a + rows as u16;
                [a, b, a + 1, b, b + 1, a + 1]
            })
        });
        mesh.unlit_mesh(vertices, indices);
    }
}

// Use the same ice, snow and skylight on both sides of the world/sky boundary.
pub(super) fn fjord_light(surface: Vec4, normal: Vec3, grain: f32) -> Vec4 {
    let light = normal.dot(vec3(-0.54, 0.71, -0.45)).max(0.);
    surface * (vec4(0.23, 0.36, 0.51, 1.) + Vec4::splat(light * 0.69 + grain * 0.12))
}

// Polar samples of Mapzen Terrain Tiles (elevation-tiles-prod/skadi).
// Global GMTED2010 and SRTM data courtesy of USGS.
fn fjord_range(mesh: &mut Batch) {
    const N: usize = 640;
    const ROWS: usize = 72;
    const DATA: &[u8; N * ROWS] = include_bytes!("../../../../assets/relief/S50W074.bin");
    let position = |i: usize, j: usize| {
        let t = j as f32 / (ROWS - 1) as f32;
        let h = DATA[i % N * ROWS + j] as f32 / 255.;
        let rise = (1. - t * 5.).max(0.).powi(2);
        let y = (h * 164. - 17.) * (1. - rise) - 145. * rise;
        radial(TAU * (i % N) as f32 / N as f32) * (149. + 182. * t) + Vec3::Y * y
    };
    grid(mesh, N, ROWS, |i, j| {
        let p = position(i, j);
        let across = position(i + 1, j) - position(i + N - 1, j);
        let away = position(i, (j + 1).min(ROWS - 1)) - position(i, j.saturating_sub(1));
        let normal = across.cross(away).normalize();
        let grain = sample((i % N * ROWS + j) as u32) - 0.5;
        let snow = (p.y - 25.) * 0.015 + (normal.y - 0.18) * 1.48 + grain * 0.46;
        let surface = Vec4::from(fade(0x89b4d5, 0xf6fbff, snow));
        (p, fjord_light(surface, normal, grain).with_w(1.).to_array())
    });
}

// Two stepped silhouettes. Fade the feet of each ridge into a common
// mist colour, even when the camera is looking almost straight down.
fn skyline(m: &mut Batch, arena: Arena, deep: u32) {
    let (near, far, peak, mist) = match arena {
        Highlands => (0x412255, 0x98567b, 0x54284d, 0xaf638b),
        Summit => (0x7188bd, 0xb6b8dc, 0xfff8ea, 0xffead5),
        Crags => (0x125859, 0x56a595, 0x72b74a, 0x66b79e),
        _ => (0xbb5e39, 0xe49755, 0xffdc81, 0xfca559),
    };
    let n = 720;
    for layer in 0..2 {
        let d = if arena == Summit { 308. - layer as f32 * 44. } else { 261. - layer as f32 * 49. };
        let paint = if layer == 0 { far } else { near };
        let count = match arena {
            Sunvault => 11,
            _ => 32,
        } + layer * 5;
        let peaks: Vec<_> = (0..count)
            .map(|i| {
                let seed = i + layer * 91 + 1;
                let a = TAU * (i as f32 + sample(seed) * 0.7) / count as f32;
                let k = sample(seed + 451);
                let height = match arena {
                    Summit => 2. + k.powi(3) * 40. + 38. * a.sin().abs().powi(10),
                    Highlands | Crags => 16. + k * k * 53.,
                    _ => 10. + k * 29.,
                } - layer as f32 * 16.;
                (a, height)
            })
            .collect();
        for i in 0..n {
            let a = TAU * i as f32 / n as f32;
            let b = TAU * (i + 1) as f32 / n as f32;
            let mut top = -25.;
            let mut cap = 0.;
            let mut face = 0.;
            for &(angle, height) in &peaks {
                let dx = ((a - angle + TAU * 0.5).rem_euclid(TAU) - TAU * 0.5) * d;
                let x = dx.abs();
                let slope = match arena {
                    Highlands | Crags => 0.26 * x + (x - 10.).max(0.) * 4.,
                    Sunvault => (x / 3.).floor() * 2.7,
                    _ => x * 1.29,
                };
                if height - slope > top {
                    top = height - slope;
                    face = dx;
                    cap = match arena {
                        Summit => (9. + height * 0.22 - slope * 0.55).max(0.),
                        Highlands | Crags => 5.,
                        Sunvault if x < 4. => 3.,
                        _ => 0.,
                    };
                }
            }
            let noise = sample(i + 21);
            if arena != Sunvault {
                top += noise * 2.;
            }
            top = top.round();
            let shade = if face > 0. { 0.75 } else { 1. };
            let panel = |m: &mut Batch, lo, hi, c1, c2| {
                let p = |angle, y| radial(angle) * d + Vec3::Y * y;
                m.quad([p(a, lo), p(b, lo), p(b, hi), p(a, hi)], Vec3::Y, [c1, c1, c2, c2], 0);
            };
            let base = tint(mist, 1.);
            let waterfall = arena == Crags && face.abs() < 1.8 && top > 18.;
            let rock = if waterfall { tint(0xa6fafa, 0.62 + noise * 0.38) } else { tint(paint, shade) };
            if cap > 0. && !waterfall {
                let col = tint(peak, shade * (0.85 + noise * 0.15));
                panel(m, top - cap, top, col, col);
            }
            panel(m, -83., if waterfall { top } else { top - cap }, base, rock);
            if layer == 1 {
                let bottom = tint(deep, 1.);
                panel(m, -184., -83., bottom, base);
                m.quad(
                    [
                        radial(a) * d - Vec3::Y * 184.,
                        radial(b) * d - Vec3::Y * 184.,
                        Vec3::NEG_Y * 210.,
                        Vec3::NEG_Y * 210.,
                    ],
                    Vec3::Y,
                    [bottom; 4],
                    0,
                );
            }
        }
    }
}

// Shear the curtains by absolute elevation. At any given height the
// columns stay in angular order, even where the lower edge bends sharply.
fn aurora() -> Mesh {
    let mut mesh = Batch::default();
    const HEIGHTS: [f32; 19] = [
        -0.24, -0.13, -0.07, -0.035, -0.014, 0., 0.018, 0.038, 0.065, 0.1, 0.16, 0.23, 0.32, 0.43, 0.55, 0.7,
        0.86, 1.05, 1.3,
    ];
    const N: usize = 1024;
    for (phase, base, reach, strength, green, violet) in
        [(2.4, 0.49, 0.43, 0.62, 0x17ffdd, 0x795bff), (0., 0.275, 0.54, 0.88, 0x04ff7d, 0xde3aff)]
    {
        // Every column shares the same color profile. Only the path of
        // the ribbon varies around the sky.
        let profile = HEIGHTS.map(|u| {
            let core = (-((u - 0.045) / 0.07).powi(2)).exp();
            let veil = if u < 0. { (u * 23.).exp() } else { (-u * 2.85).exp() };
            let alpha = strength * (0.42 * core + 0.86 * veil) * (1. - (u - 0.7).max(0.) / 0.6);
            let color = Vec4::from(fade(green, violet, ((u - 0.19) * 2.85).clamp(0., 1.)))
                .lerp(tint(0xd5ff92, 1.).into(), core * 0.32);
            color.with_w(alpha.clamp(0., 0.98)).to_array()
        });
        grid(&mut mesh, N, HEIGHTS.len(), |i, j| {
            let a = TAU * (i % N) as f32 / N as f32;
            let f = a * 3. + phase + 1.1 * (a * 2. + phase).sin();
            let fold = 2. * f + 0.94 * (7. * a - phase).cos();
            let edge = base + 0.118 * f.cos() + 0.052 * fold.sin();
            let h = edge + reach * HEIGHTS[j] * (0.91 + 0.21 * (f + 1.2).sin());
            let angle = a + h * (0.12 + 0.14 * (2. * a).cos());
            let dir = radial(angle) * h.cos() + Vec3::Y * h.sin();
            (dir * (322. - phase * 4.), profile[j])
        });
    }
    mesh.finish()
}

// Stagger the banks in angular space so they keep their separation as the sky rotates.
pub fn clouds(arena: Arena) -> Mesh {
    let (shade, light) = match arena {
        Fjord => return aurora(),
        Caldera | Spires => return Batch::default().finish(),
        Breakwater => (0xa95174, 0xffde9d),
        Highlands => (0x773f82, 0xffb3bc),
        Sunvault => (0xd39069, 0xfff5cc),
        Crags => (0x58999a, 0xfffbdc),
        Summit => (0xa5bcdf, 0xfff9ea),
    };
    let mut mesh = Batch::default();
    for (row, count, elevation) in [(0, 9, 0.39), (1, 13, -0.19), (2, 10, -0.53), (3, 7, -0.88)] {
        if row > 0 && !matches!(arena, Summit | Sunvault) {
            continue;
        }
        for i in 0..count {
            let seed = 1000 * (arena as u32 + 1) + row * 200 + i * 13;
            let angle = TAU * (i as f32 + row as f32 * 0.43 + sample(seed) * 0.23) / count as f32;
            let h = elevation + (sample(seed + 1) - 0.5) * 0.18;
            let dir = radial(angle) * h.cos() + Vec3::Y * h.sin();
            let right = radial(angle + FRAC_PI_2);
            let up = right.cross(dir);
            let spread = if arena == Summit && row > 0 { 1.65 } else { 1. };
            let width = spread * 218. * h.cos() * TAU / count as f32 * (0.46 + 0.26 * sample(seed + 2));
            let center = dir * 218.;
            // A diffuse skirt and overlapping sunlit lobes, with feathered rims.
            for j in 0..10 {
                let s = seed * 31 + j * 3;
                let x = (j as f32 - 5.) * 0.092;
                let size = (0.21 + 0.1 * sample(s) - x.abs() * 0.32) * width;
                let (p, w, v) = if j == 0 {
                    (center, width * 0.61, width * 0.14)
                } else {
                    (
                        center + right * x * width + up * size * sample(s + 1) * 0.4,
                        size,
                        size * (0.48 + 0.43 * sample(s + 2)),
                    )
                };
                let vertex = |k: u32, r: f32, alpha: f32| {
                    let a = TAU * k as f32 / 16.;
                    let y = r * a.sin();
                    let mut color = fade(shade, light, 0.44 + 0.54 * y + 0.14 * r * a.cos());
                    color[3] = alpha
                        * if j == 0 {
                            0.44
                        } else if row == 0 {
                            0.62
                        } else {
                            0.8
                        };
                    (p + right * (w * r * a.cos()) + up * (v * y), color)
                };
                for k in 0..16 {
                    for ((a, inner), (b, outer)) in [((0., 1.), (0.63, 0.88)), ((0.63, 0.88), (1., 0.))] {
                        let corners = [
                            vertex(k, a, inner),
                            vertex(k, b, outer),
                            vertex(k + 1, b, outer),
                            vertex(k + 1, a, inner),
                        ];
                        mesh.quad(corners.map(|c| c.0), -dir, corners.map(|c| c.1), 0);
                    }
                }
            }
        }
    }
    if arena == Summit {
        for (origin, rotation, scale) in island_poses() {
            let lip = origin + rotation * vec3(-12., 1., 4.) * scale;
            let right = rotation * Vec3::Z * (2. * scale);
            let down = Vec3::Y * (58. * scale);
            let water = tint(0x87e5fa, 1.);
            let mut clear = water;
            clear[3] = 0.;
            for axis in [right, rotation * Vec3::X * (1.25 * scale)] {
                mesh.quad(
                    [lip - axis, lip + axis, lip + axis - down, lip - axis - down],
                    Vec3::Y,
                    [water, water, clear, clear],
                    0,
                );
            }
        }
    }
    mesh.finish()
}

fn zeppelin(m: &mut Batch, a: f32, k: f32, radius: f32, height: f32) {
    let mut ship =
        Part::new(m, radial(a) * radius + Vec3::Y * height, Quat::from_rotation_y(-a - FRAC_PI_2 + 0.2), k);
    let hide = 0xffd69a;
    let trim = 0x9d3542;
    let dark = 0x41283a;
    // Overlapping longitudinal ribs give the envelope a rounded, faceted section.
    for j in -13i32..=13 {
        let r = (1. - (j as f32 / 13.6).powi(2)).sqrt() * 10.;
        let c = match j.abs() {
            8 | 9 | 13 => trim,
            7 | 10 => 0xd88439,
            _ => hide,
        };
        for t in 0..4 {
            ship.turn(
                vec3(j as f32 * 2., 0., 0.),
                vec3(2.03, 2. * r, 0.83 * r),
                Quat::from_rotation_x(t as f32 * TAU / 16.),
                c,
            );
        }
    }
    for s in [-1., 1.] {
        ship.add(vec3(-23., s * 7., 0.), vec3(8., 7., 1.), trim);
        ship.add(vec3(-25., s * 11., 0.), vec3(5., 3., 1.), 0xffbd56);
        ship.add(vec3(-24., 0., s * 7.), vec3(8., 1., 9.), trim);
        ship.add(vec3(0., 0., s * 10.), vec3(12., 2., 0.6), trim);
        for x in [-12., -5., 5., 12.] {
            ship.turn(vec3(x, -10., s * 4.), vec3(0.42, 10., 0.42), Quat::from_rotation_x(-s * 0.45), dark);
        }
        for j in -4..=4 {
            ship.add(vec3(j as f32 * 2.4, -15., s * 2.6), vec3(1.6, 1.3, 0.25), 0xffe379);
        }
    }
    ship.add(vec3(0., -13., 0.), vec3(29., 1., 6.), 0xc37842);
    ship.add(vec3(0., -15., 0.), vec3(24., 4., 5.), dark);
    ship.add(vec3(0., -17., 0.), vec3(18., 1., 4.), 0xd87e39);
    ship.add(vec3(-14., -14., 0.), vec3(4., 2., 2.), dark);
    ship.add(vec3(-16., -14., 0.), vec3(0.6, 7., 0.7), 0x693545);
}

fn lanterns(m: &mut Batch) {
    for i in 1..=170 {
        let p = radial(i as f32 * 2.4) * 156. + Vec3::Y * (11. + sample(i) * 99.);
        let k = 0.48 + sample(i + 300).powi(3) * 2.2;
        let mut l = Part::new(m, p, Quat::IDENTITY, k);
        l.add(Vec3::ZERO, vec3(1.6, 2.1, 1.6), 0xff8039);
        l.add(Vec3::NEG_Y, vec3(1.5, 0.6, 1.5), 0xffe593);
        l.add(Vec3::Y, vec3(1.35, 0.38, 1.35), 0xe63c24);
        l.add(Vec3::NEG_Y * 1.8, vec3(0.25, 1., 0.25), 0xdd4442);
    }
}

fn debris(m: &mut Batch) {
    for i in 1..=195 {
        let a = i as f32 * 2.4;
        let p = radial(a) * 184. + Vec3::Y * (a.sin() * 47. - 54. + sample(i) * 38.);
        let k = 0.6 + sample(i + 421).powi(4) * 9.;
        let mut rock = Part::new(m, p, Quat::from_euler(EulerRot::XYZ, a, 2. * a, 0.4), k);
        rock.add(Vec3::ZERO, vec3(1.9, 1.4, 1.3), 0x342757);
        rock.add(Vec3::Y * 0.69, vec3(1.36, 0.21, 1.1), 0x9d69db);
        rock.add(Vec3::NEG_Y * 0.78, Vec3::splat(1.), 0x1e1a3b);
    }
}

// The colonnades and their falls share the same drifting sky transform.
// Stagger their heights and leave a gap above each team's central flag.
fn island_poses() -> impl Iterator<Item = (Vec3, Quat, f32)> {
    [
        (0.32, 83., 1.05),
        (1.14, 127., 0.78),
        (2.03, 68., 0.92),
        (2.81, 110., 1.23),
        (3.89, 107., 0.75),
        (4.72, 81., 1.18),
        (5.97, 105., 0.87),
    ]
    .into_iter()
    .map(|(angle, height, scale)| {
        (radial(angle) * 232. + Vec3::Y * height, Quat::from_rotation_y(-angle), scale)
    })
}

fn islands(m: &mut Batch) {
    for (pos, rotation, scale) in island_poses() {
        let mut isle = Part::new(m, pos, rotation, scale);
        for j in 0..6 {
            let w = 26. - j as f32 * 4.;
            isle.add(Vec3::NEG_Y * (j as f32 * 4.), vec3(w, 4., w), if j == 0 { 0x85c596 } else { 0x6896c2 });
        }
        for z in [-9., -3., 3., 9.] {
            isle.add(vec3(0., 10., z), vec3(2.5, 16., 2.5), 0xffefd5);
            isle.add(vec3(0., 17., z), vec3(3.6, 2., 3.6), 0xffbd67);
        }
        isle.add(vec3(0., 19., 0.), vec3(5., 3., 24.), 0xffefd5);
    }
}

// Wrap a sparse field in world coordinates, so particles do not follow head motion.
pub fn weather(mesh: &mut Batch, arena: Arena, eye: Vec3, t: f32) {
    let (speed, drift, paint, size) = match arena {
        Fjord => (-2.2, 1.4, 0xf3f7ff, 0.079),
        Highlands => (-1.6, 1.9, 0xffbace, 0.115),
        Caldera => (2.1, 0.4, 0xff9931, 0.075),
        Crags => (-0.7, 0.9, 0xffdf6a, 0.078),
        Sunvault => (0.65, 0.8, 0xffdf8a, 0.072),
        Breakwater => (0.8, 1.7, 0xbafaff, 0.06),
        Spires => (0.35, 0.4, 0xc3a3ff, 0.09),
        Summit => (0.65, 1.2, 0xffdf83, 0.09),
    };
    for i in 1..=if arena == Fjord { 510 } else { 340 } {
        let phase = sample(i) * TAU + t;
        let world = vec3(
            40. * sample(i + 311) + drift * t + phase.sin(),
            30. * sample(i + 877) + t * speed,
            40. * sample(i + 529) + phase.cos(),
        );
        let delta = world - eye;
        let offset = vec3(
            (delta.x + 20.).rem_euclid(40.) - 20.,
            (delta.y + 15.).rem_euclid(30.) - 15.,
            (delta.z + 20.).rem_euclid(40.) - 20.,
        );
        let dist = offset.length();
        if !(3.0..15.).contains(&dist) {
            continue;
        }
        let r = size * ((15. - dist) * 0.28).min(1.) * ((dist - 3.) * 0.5).min(1.);
        let rot = Quat::from_euler(EulerRot::XYZ, phase, phase * 1.6, t);
        mesh.rotated(eye + offset, vec3(r, r * 0.36, r * 0.73), rot, paint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn aurora_curtains_never_fold_over_in_projection() {
        let mesh = aurora();
        let vertices = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let indices: Vec<_> = mesh.indices().unwrap().iter().collect();
        for tri in indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| Vec3::from(vertices[i]));
            assert!((b - a).cross(c - a).dot(a) < 0., "aurora doubles back at {a:?}");
        }
    }

    #[test]
    fn breakwater_airships_clear_the_shore_throughout_their_orbit() {
        let (_, ships) = build(Breakwater, crate::theme::theme(Breakwater).sky);
        let (shore, _) = crate::models::wonder::landscape(Breakwater);
        let mut radius = 0_f32;
        let mut bottom = f32::INFINITY;
        for &v in ships.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap() {
            radius = radius.max(Vec3::from(v).xz().length());
            bottom = bottom.min(v[1]);
        }
        // Yaw preserves radius. Allow for the vertical bob and a margin for
        // terrain faces that reach inward from beyond the flight path.
        let peak = shore
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .iter()
            .filter(|v| Vec3::from(**v).xz().length() < radius + 10.)
            .map(|v| v[1])
            .fold(0_f32, f32::max);
        assert!(bottom - 1.4 > peak + 5., "fleet bottom {bottom}, peak {peak}, radius {radius}");
    }

    #[test]
    fn sky_layers_stay_outside_play_and_inside_the_far_plane() {
        for arena in Arena::ALL {
            let (fixed, moving) = build(arena, crate::theme::theme(arena).sky);
            let scale = if arena == Sunvault { 1. } else { 4.5 };
            let far = if arena == Sunvault { 500. } else { 1800. };
            let bounds = arena.bounds().as_vec3();
            let span = (bounds * vec3(2., 1., 2.)).length();
            for (mesh, empty) in [
                (fixed, arena == Caldera),
                (moving, matches!(arena, Fjord | Caldera | Crags)),
                (clouds(arena), matches!(arena, Caldera | Spires)),
            ] {
                let Some(VertexAttributeValues::Float32x3(vertices)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("missing {arena:?} sky geometry")
                };
                assert_eq!(vertices.is_empty(), empty, "{arena:?}");
                for &v in vertices {
                    let distance = Vec3::from(v).length() * scale;
                    assert!((span..far).contains(&distance), "{arena:?} {v:?}");
                }
            }
        }
    }
}
