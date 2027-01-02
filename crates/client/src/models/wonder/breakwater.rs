use super::*;
use crate::models::sky;
use bevy::mesh::VertexAttributeValues;
use rift_arena::SEA_LEVEL;

// Split the headlands into tall, uneven basalt columns. The outer edge
// breaks down into shoals, with a bright line of surf around the foot.
fn skerry(p: &mut Part, seed: u32, height: f32, radius: f32) {
    for i in 0..45 {
        let d = (i as f32 / 45.).sqrt();
        let angle = i as f32 * 2.4;
        let r = radius * d;
        let h = height * (1. - d.powi(3)) * (0.72 + sample(seed + i) * 0.43);
        let width = radius * (0.22 + sample(seed + 47 + i) * 0.21);
        let center = p.pos + p.rot * vec3(r * angle.cos(), 0., r * angle.sin() * 0.72);
        let k = seed * 100 + i;
        let rock = [0x675455, 0x76575a, 0x614851, 0x645663][i as usize % 4];
        mound(p.mesh, center + Vec3::Y * h * 0.25, vec3(width, h * 0.81, width * 1.12), k, rock);
        if h > 4. {
            let at = center + Vec3::Y * h * 0.86;
            mound(p.mesh, at, vec3(width * 0.72, h * 0.2, width * 0.76), k, 0x515e3c);
            if height > 20. && sample(k + 34) > 0.42 {
                fir(p.mesh, at + Vec3::Y * h * 0.16, k, tint(0x515e3c, 1.));
            }
        }
        if d > 0.8 {
            let at = center + Vec3::Y * 0.12;
            mound(p.mesh, at, vec3(width * 1.33, 0.15, width * 1.27), k, 0x498c82);
            mound(p.mesh, at + Vec3::Y * 0.16, vec3(width * 1.15, 0.15, width * 1.11), k, 0xbad8c4);
            for j in 0..5 {
                let v = Quat::from_rotation_y((j + k) as f32 * 2.4) * Vec3::Z * width * 1.23;
                let size = width * (0.12 + sample(k + j) * 0.27);
                mound(p.mesh, at + v, vec3(size, size * 0.79, size * 1.42), k + j, rock);
            }
        }
    }
}

fn lighthouse(p: &mut Part) {
    disc(p, 0., 7., 4., 0x37334e);
    for j in 0..6 {
        let y = 4. + j as f32 * 4.;
        let r = 5.2 - j as f32 * 0.43;
        disc(p, y, r, 4., if j % 3 == 1 { 0xff1856 } else { 0xffebcc });
        for side in [-1., 1.] {
            p.add(vec3(0., y, side * r), vec3(1.3, 2.2, 0.33), 0x1b1241);
            p.add(vec3(0., y, side * (r + 0.2)), vec3(0.72, 1.53, 0.14), 0x52fff6);
            p.add(vec3(0., y - 1.2, side * r), vec3(1.66, 0.22, 0.9), 0xffbb39);
        }
    }
    disc(p, 26.5, 4.8, 1., 0x322940);
    disc(p, 27.1, 4.7, 0.3, 0xff8104);
    disc(p, 29.5, 3.1, 4.5, 0xffffc2);
    for i in 0..8 {
        let q = Quat::from_rotation_y((i as f32 + 0.5) * TAU / 8.);
        p.turn(q * vec3(0., 29.5, 3.33), vec3(0.35, 4.65, 0.35), q, 0x39263c);
        p.turn(q * vec3(0., 28., 4.8), vec3(0.21, 1.8, 0.21), q, 0x39263c);
    }
    for i in 0..24 {
        let q = Quat::from_rotation_y(i as f32 * TAU / 24.);
        p.turn(q * vec3(0., 28.9, 4.82), vec3(1.3, 0.18, 0.19), q, 0x311342);
        if i % 3 == 0 {
            p.turn(q * vec3(0., 29.1, 4.82), Vec3::splat(0.42), q, 0xffdd38);
            p.turn(
                q * vec3(0., 25., 3.64),
                vec3(0.32, 3.35, 0.46),
                q * Quat::from_rotation_x(0.49),
                0x96244e,
            );
        }
    }
    disc(p, 30.7, 3.15, 0.19, 0xffb20a);
    disc(p, 32., 4.2, 0.6, 0x322940);
    for i in 0..4 {
        disc(p, 32.8 + i as f32, 3.75 - i as f32 * 0.9, 1., 0xe51952);
    }
    p.add(Vec3::Y * 37., vec3(0.42, 3., 0.42), 0xffb450);
}

// Long, glacially cut arms between the ports. Their banks curve as the
// valley climbs, so that each channel winds out of sight.
fn bank(a: f32) -> f32 {
    let mut r =
        199. + 19. * (a * 7.).sin() + 10. * (a * 13.).cos() + 4. * (a * 37.).sin() + 2. * (a * 87.).cos();
    for axis in [-1.46, -2.54, 0.53, 1.98] {
        r += 145. * (-85. * (1. - (a - axis).cos())).exp();
    }
    r
}

// Keep the piers above open water and grade each bank into the rear terrace.
// The same transform places the retaining walls and the houses.
struct Port {
    origin: Vec3,
    rot: Quat,
    scale: f32,
}

fn ports() -> [Port; 4] {
    let dock = |a: f32, scale| Port {
        origin: vec3(a.cos(), 0., a.sin()) * (bank(a) - 14.) + Vec3::Y * SEA_LEVEL,
        rot: Quat::from_rotation_y(-PI * 0.5 - a),
        scale,
    };
    [
        Port { origin: vec3(-125., SEA_LEVEL, -28.), rot: Quat::from_rotation_y(PI * 0.5), scale: 1. },
        dock(-0.89, 0.83),
        dock(1.27, 0.91),
        dock(-1.92, 0.66),
    ]
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn grade(ports: &[Port; 4], mut pos: Vec3) -> (Vec3, bool) {
    let mut planted = true;
    for (i, port) in ports.iter().enumerate() {
        let local = port.rot.inverse() * (pos - port.origin) / port.scale;
        let rear = if i % 2 == 0 { 29. } else { 18. };
        let edge = (local.x.abs() - 61.).max(local.z - 27.).max(-local.z - rear);
        if edge < 14. {
            let cut = ((3. - local.z) * 0.45).clamp(-1.3, 13.) - 2.8;
            let ceiling = SEA_LEVEL + (cut + 0.6 * edge.max(0.)) * port.scale;
            pos.y += (ceiling - pos.y).min(0.) * (1. - ease(edge / 14.));
            planted &= edge > 4.;
        }
    }
    (pos, planted)
}

// A broken second skyline appears in the passes along the four inlets.
// Widen the existing inlet for the width of both decks and the solar disc.
// Both terrain layers must leave the same sightline open.
fn sunrise_pass(a: f32, radius: f32) -> f32 {
    let cross = (a - sky::BREAKWATER_AZIMUTH).abs() * 0.5;
    let offset = 2. * cross.sin().abs() * radius;
    ease((offset - 54. - 0.12 * radius) / (0.25 * radius))
}

fn morning_light(n: Vec3) -> f32 {
    let a = sky::BREAKWATER_AZIMUTH;
    let sun = vec3(a.cos(), 0.28, a.sin()).normalize();
    0.37 + 0.14 * n.y + 1.85 * n.dot(sun).max(0.).powi(2)
}

fn watershed(stone: &mut Batch) {
    const N: usize = 512;
    const ROWS: usize = 17;
    let at = |i: usize, j: usize| {
        let a = TAU * (i % N) as f32 / N as f32;
        let t = j as f32 / (ROWS - 1) as f32;
        let r = 412. + 260. * t + 20. * (7. * a).sin();
        let folds = 0.28 * (9. * a + 1.6 * t).sin()
            + 0.16 * (23. * a + 3. * t).cos()
            + 0.075 * (47. * a - 4. * t).sin()
            + 0.035 * (117. * a).cos();
        let h = (t * PI).sin() * (182. + 185. * folds + 10. * sample((i % N * ROWS + j) as u32));
        vec3(a.cos() * r, h * sunrise_pass(a, r) - 15., a.sin() * r)
    };
    let vertices = (0..N).flat_map(|i| {
        (0..ROWS).map(move |j| {
            let p = at(i, j);
            let across = at(i + 1, j) - at(i + N - 1, j);
            let along = at(i, (j + 1).min(ROWS - 1)) - at(i, j.saturating_sub(1));
            let n = across.cross(along).normalize_or_zero();
            let face = Vec4::from(tint(0x90675c, morning_light(n)));
            let mist = 0.13 + 0.58 * ease((160. - p.y) / 160.);
            (p, face.lerp(tint(0xffbb78, 1.).into(), mist).to_array())
        })
    });
    let indices = (0..N).flat_map(|i| {
        (0..ROWS - 1).flat_map(move |j| {
            let a = (i * ROWS + j) as u16;
            let b = (((i + 1) % N) * ROWS + j) as u16;
            [a, b, a + 1, b, b + 1, a + 1]
        })
    });
    stone.unlit_mesh(vertices, indices);
}

// Staggered whorls of boughs catch the low western light. Each whorl
// overlaps the one below it, with dark recesses between the branch tips.
fn fir(stone: &mut Batch, pos: Vec3, seed: u32, ground: [f32; 4]) {
    let distance = pos.xz().length();
    let far = ease((distance - 105.) / 82.);
    let h = (5. + 14. * sample(seed + 706)) * (1. - 0.58 * far);
    let r = h * (0.13 + 0.1 * sample(seed + 47));
    let lean = vec3(sample(seed + 4) - 0.5, 0., sample(seed + 13) - 0.5) * h * 0.19;
    let color = [0x25372f, 0x343d30, 0x45472e, 0x243633, 0x202c2e][seed as usize % 5];
    let sun = Vec2::from_angle(sky::BREAKWATER_AZIMUTH);
    let exposure = 0.18 + 0.82 * ease(-pos.xz().normalize_or_zero().dot(sun));
    let shade = |value, light: f32| {
        let needles = Vec4::from(tint(color, value));
        let lit = needles + vec4(0.19, 0.085, 0.013, 0.) * light * exposure;
        lit.lerp(ground.into(), 0.68 * far).to_array()
    };
    let near = distance < 187.;
    let tiers = if near { 7 } else { 4 };
    let sides = if near { 16 } else { 10 };
    let mut vertices = Vec::with_capacity((tiers * (sides + 1)) as usize);
    let mut faces = Vec::with_capacity((tiers * sides * 3) as usize);
    if near {
        stone.cube(pos, vec3(0.23 * r, h * 0.75, 0.23 * r), 0x503635);
    }
    for j in 0..tiers {
        let t = j as f32 / tiers as f32;
        let base = pos + lean * t + Vec3::Y * (h * (0.13 + 0.83 * t) - 0.12 * h * far);
        let top = base + Vec3::Y * h * (0.47 - 0.27 * t);
        let id = vertices.len() as u16;
        vertices.push((top, shade(0.52 + t * 0.81, t.powi(3))));
        for i in 0..sides {
            let k = seed + j * 71 + i;
            let a = seed as f32 + 2.4 * j as f32 + TAU * i as f32 / sides as f32;
            let tip = i % 2 == 0;
            let span = r * (1. - t * 0.84) * (0.82 + 0.47 * sample(k)) * if tip { 1. } else { 0.56 };
            let y = h * (0.08 * sample(k + 37) - if tip { 0.05 } else { 0. });
            let light = (0.55 + 0.43 * t + 0.28 * sample(k + 41)) * if tip { 1. } else { 0.47 };
            let direct = Vec2::from_angle(a).dot(sun).max(0.).powi(3) * t * light;
            vertices.push((base + vec3(span * a.cos(), y, span * a.sin()), shade(light, direct)));
            faces.extend([id + 1 + i as u16, id, id + 1 + ((i + 1) % sides) as u16]);
        }
    }
    stone.unlit_mesh(vertices.into_iter(), faces.into_iter());
}

// Flattened, fractured stones also form the low mounds of juniper
// between the trunks. Shade the underside towards the wet ground.
fn mound(stone: &mut Batch, pos: Vec3, size: Vec3, seed: u32, paint: u32) {
    let edge = |i: u32| {
        let i = i % 6;
        let a = seed as f32 + i as f32 * TAU / 6.;
        let ray = vec3(a.cos(), 0., a.sin()) * (0.76 + 0.43 * sample(seed + i));
        (
            pos + size * (ray - Vec3::Y * 0.48),
            pos + size * (ray * 0.72 + Vec3::Y * (0.38 + sample(seed + i + 13) * 0.43)),
        )
    };
    let top = pos + size * vec3(0.12, 0.96, 0.13);
    for j in 0..6 {
        let (a, b) = edge(j);
        let (d, c) = edge(j + 1);
        let light = 0.61 - 0.31 * (b.z - pos.z) / size.z + sample(seed + j + 8) * 0.38;
        let base = tint(paint, light * 0.32);
        let cap = tint(paint, light);
        stone.quad([a, b, c, d], Vec3::Y, [base, cap, cap, base], 0);
        let bright = tint(paint, light + 0.3);
        stone.quad([b, top, top, c], Vec3::Y, [cap, bright, bright, cap], 0);
    }
}

fn coastline(stone: &mut Batch, mist: &mut Batch, ports: &[Port; 4]) {
    const N: usize = 768;
    const ROWS: usize = 84;
    let mut grid = Vec::with_capacity(N * ROWS);
    let mut groves = Vec::new();
    for i in 0..N {
        let a = TAU * i as f32 / N as f32;
        let radius = bank(a);
        let ray = vec3(a.cos(), 0., a.sin());
        if i % 35 == 0 && sunrise_pass(a, radius) > 0. {
            haze(mist, ray * (radius + 17.) + Vec3::Y * 23., 97., 30., 0xffbda2);
        }
        for j in 0..ROWS {
            let seed = (i * ROWS + j) as u32;
            let d = j as f32 - 2.;
            let back = d * (2.1 + 0.021 * d);
            let irregular = 1.8 * (a * 63.).sin() + 0.8 * (a * 137.).sin() + 0.55 * (a * 243.).cos();
            let p = ray * (radius + back + irregular * (1. - ease(back / 32.)));
            let folds = 0.42 * (p.x * 0.041 + p.z * 0.025).sin()
                + 0.28 * (p.z * 0.072 - p.x * 0.047).cos()
                + 0.18 * (0.133 * p.x + 0.096 * p.z).cos()
                + 0.07 * (0.32 * p.z - p.x * 0.17).sin()
                + 0.05 * sample(seed);
            let rise = (back / 111.).clamp(0., 1.);
            let erosion = (p.x * 0.25 + 1.8 * folds + p.z * 0.17).sin().abs()
                + 0.54 * (p.z * 0.35 - p.x * 0.21 + folds).cos().abs()
                + 0.44 * sample(seed + 113);
            let h = if j < 3 {
                d * 0.7 + 0.29 + 0.39 * folds + 0.28 * (erosion - 1.)
            } else {
                0.3 + (erosion - 0.68) * back.min(42.) * 0.17
                    + back.min(30.) * (0.34 + 0.27 * folds)
                    + rise * (63. + 26. * (a * 9.).sin() + 22. * (a * 3.).cos() + 47. * folds)
                    + 12. * (back * 0.054 + folds).sin() * rise
            };
            // Let the ridge descend behind its crest instead of terminating
            // in a vertical cut where the last samples reach the sky.
            let slope = ((j as f32 - 62.) / 21.).clamp(0., 1.);
            let pass = sunrise_pass(a, radius + back);
            let height = (h * (1. - slope) - slope * 8.).lerp(-4., 1. - pass);
            let (pos, planted) = grade(ports, p + Vec3::Y * (SEA_LEVEL + height));
            grid.push(pos);
            if !planted || pos.y < SEA_LEVEL {
                continue;
            }
            let grove = folds + 0.42 * (p.x * 0.17 - p.z * 0.11).sin();
            if (4..34).contains(&j)
                && h < back * 1.1 + 4.
                && sample(seed + 811) < (0.24 + 0.39 * grove) * (1. - rise * 0.7)
            {
                groves.push(grid.len() - 1);
            }
            if j == 2 && sample(seed + 417) > 0.48 {
                let w = 0.8 + sample(seed + 41) * 2.7;
                for k in 0..3 {
                    let r = w * (1. - k as f32 * 0.32);
                    let at = pos - ray * r + ray.cross(Vec3::Y) * k as f32 * r * 1.6;
                    mound(
                        stone,
                        at,
                        vec3(r, r * 0.86, r * 1.35),
                        seed + k,
                        if k == 0 { 0x52414a } else { 0x77615e },
                    );
                }
            }
        }
    }
    let terrain = |k: usize| {
        let p = grid[k];
        let j = k % ROWS;
        let along = grid[(k + ROWS) % grid.len()] - grid[(k + grid.len() - ROWS) % grid.len()];
        let depth = grid[k + usize::from(j + 1 < ROWS)] - grid[k - usize::from(j > 0)];
        let n = along.cross(depth).normalize_or_zero();
        let k_light = morning_light(n) + sample(k as u32) * 0.09;
        let height = p.y - SEA_LEVEL;
        let patch =
            (p.x * 0.063 + p.z * 0.085).sin() + 0.57 * (p.z * 0.25 - p.x * 0.13).cos() + sample(k as u32)
                - 0.5;
        let rock = ease((0.79 - n.y) * 3.1 + 0.29 * patch);
        let forest = ease((height + patch * 4.) / 13.) * (1. - ease((height + patch * 14. - 18.) / 44.));
        let low = Vec4::from(tint(0x75814b, k_light)).lerp(tint(0x264939, k_light).into(), forest);
        let scree = Vec4::from(tint(0x66505b, k_light))
            .lerp(tint(0xa17a5b, k_light).into(), ease((height - 34.) / 50.));
        let land = low.lerp(scree, rock.max(ease((height + patch * 12. - 22.) / 48.)));
        let wet = Vec4::from(tint(0x376564, k_light))
            .lerp(tint(0xb09a71, k_light).into(), ease((height + 0.5) * 1.3));
        let color = wet.lerp(land, ease((height + patch * 0.94) / 3.2));
        (color.to_array(), n.y)
    };
    // Place small stands within each grassy triangle. Inherit the slope's
    // lighting so distant crowns merge into the same layer as their roots.
    for k in groves {
        let (ground, up) = terrain(k);
        if up < 0.69 {
            continue;
        }
        let p = grid[k];
        if k % ROWS < 17 && up > 0.8 {
            let seed = k as u32;
            let w = 0.9 + sample(seed + 419) * 1.65;
            mound(stone, p, vec3(w, w * 0.56, w), seed, 0x485438);
        }
        let along = grid[(k + ROWS) % grid.len()] - p;
        let inland = grid[k + 1] - p;
        for i in 0..3 {
            let seed = k as u32 + i * 73001;
            let u = (i as f32 + sample(seed + 7)) / 3.;
            let v = (1. - u) * sample(seed + 21);
            fir(stone, p + along * u + inland * v, seed, ground);
        }
    }
    let vertices = grid.iter().enumerate().map(|(k, &p)| (p, terrain(k).0));
    let indices = (0..N).flat_map(|i| {
        (0..ROWS - 1).flat_map(move |j| {
            let a = (i * ROWS + j) as u16;
            let b = (((i + 1) % N) * ROWS + j) as u16;
            [a, b, a + 1, b, b + 1, a + 1]
        })
    });
    stone.unlit_mesh(vertices, indices);
}

// Sheltered pine islands divide the lake into a shipping lane and a
// shallower passage behind the lighthouse.
fn headland(stone: &mut Batch, ports: &[Port; 4], base: Vec3, extent: Vec3, yaw: f32, seed: u32) {
    let point = |i: u32, j: u32| {
        let a = TAU * (i % 64) as f32 / 64.;
        let t = j as f32 / 10.;
        let r = (1. - t)
            * (1. + 0.08 * (a * 5.).sin() + 0.12 * (a * 3. + yaw).cos() + 0.07 * sample(seed + i % 64));
        let y = if j == 0 {
            -1.
        } else {
            0.26 + (t - 0.1)
                * extent.y
                * (1. + (1. - t) * (0.35 * (a * 4.).sin() + 0.33 * sample(seed + i % 64 + j)))
        };
        grade(
            ports,
            base + Quat::from_rotation_y(yaw) * vec3(r * a.cos() * extent.x, y, r * a.sin() * extent.z),
        )
    };
    for i in 0..64 {
        for j in 0..10 {
            let (p, planted) = point(i, j);
            let v = [p, point(i, j + 1).0, point(i + 1, j + 1).0, point(i + 1, j).0];
            let n = (v[1] - p).cross(v[3] - p).normalize_or_zero();
            let light = 0.73 + n.y * 0.31 - n.z * 0.29;
            let colors = v.map(|at| {
                let patch = (at.x * 0.24 + at.z * 0.33).sin() + 0.69 * (at.z * 0.51 - at.x * 0.17).cos();
                let h = at.y - SEA_LEVEL;
                let sand =
                    Vec4::from(tint(0x386c66, light)).lerp(tint(0x9a865f, light).into(), ease(h + 0.64));
                let grass = Vec4::from(tint(0x385335, light))
                    .lerp(tint(0x694e52, light).into(), ease((0.81 - n.y) * 4. + 0.41 * patch));
                sand.lerp(grass, ease((h + patch * 0.67) / 3.5)).to_array()
            });
            stone.quad(v, n, colors, 0);
            if !planted || p.y < SEA_LEVEL {
                continue;
            }
            let k = seed + i * 79 + j;
            if j == 1 && sample(k) > 0.42 {
                let r = 0.58 + sample(k + 442) * 2.1;
                mound(stone, p, vec3(r, r * 0.84, r * 1.3), k, 0x57494b);
            }
            if (2..7).contains(&j) && sample(k + 718) > 0.65 {
                let r = 1.4 + sample(k + 391) * 2.;
                mound(
                    stone,
                    p,
                    vec3(r, r * 0.7, r),
                    k,
                    if sample(k + 34) > 0.35 { 0x41633f } else { 0x8a7539 },
                );
            }
            if j > 2 && j < 9 && sample(seed + i * 14 + j) > 0.76 {
                fir(stone, p, seed + i * 79 + j, colors[0]);
            }
        }
    }
}

fn cottage(p: &mut Part, seed: u32) {
    let wall = [0xffdca2, 0xe69d61, 0xf6c991, 0xca7753, 0x72a7a5][seed as usize % 5];
    let roof = [0xb74431, 0x643145, 0xc95d36, 0x2d515b][seed as usize % 4];
    let floors = 1 + (sample(seed + 317) * 2.99) as u32;
    let h = 3.2 * floors as f32;
    p.add(Vec3::Y * (h * 0.5), vec3(7., h, 7.), wall);
    for j in 0..4 {
        let k = j as f32;
        p.add(Vec3::Y * (h + k * 0.61), vec3(7. - 1.75 * k, 0.65, 7.), wall);
    }
    for side in [-1., 1.] {
        p.turn(vec3(side * 2., h + 1.1, 0.), vec3(5., 0.56, 8.5), Quat::from_rotation_z(-0.61 * side), roof);
        p.add(vec3(side * 3.34, h * 0.5, 3.51), vec3(0.36, h, 0.28), 0x794437);
        for j in 0..floors {
            let at = vec3(side * 1.98, 1.81 + 3.2 * j as f32, 3.56);
            p.add(at, vec3(1.7, 2.1, 0.25), 0x493244);
            p.add(
                at + Vec3::Z * 0.17,
                vec3(1.1, 1.58, 0.16),
                if sample(seed + j) > 0.27 { 0xffde72 } else { 0x368486 },
            );
        }
    }
    p.add(vec3(0., 1.18, 3.6), vec3(1.48, 2.4, 0.32), 0x4e2e38);
    p.add(vec3(1.9, h + 2.28, -1.65), vec3(1., 3., 1.), 0x874344);
}

// Three terraces rise from a pile-supported wharf to the woods. The east
// end of the pier meets the keeper's steps on the lighthouse island.
fn harbor(mut quay: Part, district: u32) {
    for tier in 0..(3 - district % 2) {
        let y = 2. + tier as f32 * 5.;
        let z = -(tier as f32) * 11.;
        let length = 124. - tier as f32 * 11.;
        quay.add(vec3(0., y * 0.5 - 1., z), vec3(length, y + 2., 14.), 0x674654);
        quay.add(vec3(0., y, z), vec3(length + 0.5, 0.6, 14.5), 0xce9369);
        // Dark courses at the tide line, with weathered fenders along
        // the waterfront and talus where the terraces step into the hill.
        if tier == 0 {
            quay.add(vec3(0., 0.22, 7.), vec3(length, 0.86, 0.37), 0x42343c);
            for j in -15..=15 {
                let x = j as f32 * 4.;
                quay.add(vec3(x, 1., 7.29), vec3(0.42, 3.54, 0.56), 0x51313a);
                quay.add(vec3(x, 2.77, 7.29), vec3(0.49, 0.15, 0.62), 0xb48f69);
            }
        }
        for side in [-1., 1.] {
            for j in 0..12 {
                let seed = 137 * district + 23 * tier + j + u32::from(side > 0.) * 71;
                let local =
                    vec3(side * (length * 0.5 + sample(seed) * 2.), 0., z + 12. * sample(seed + 13) - 6.);
                let at = quay.pos + quay.rot * local * quay.scale;
                let height = y * (0.66 + 0.38 * sample(seed + 29)) * quay.scale;
                let width = 1.6 + sample(seed + 57) * 3.;
                mound(quay.mesh, at, vec3(width, height, width), seed, 0x64525a);
                if tier > 0 && j % 3 == 0 {
                    mound(quay.mesh, at + Vec3::Y * height * 0.7, vec3(width, 2., width), seed, 0x475a35);
                }
            }
        }
        for i in 0..(12 - tier) {
            let seed = tier * 24 + i + district * 109;
            let x = i as f32 * 10. - length * 0.5 + 6.;
            if i == 6 || (tier > 0 && sample(seed + 25) < 0.15) {
                continue;
            }
            let at = vec3(x, y + 0.3, z + sample(seed + 238) * 2. - 1.);
            let yaw = Quat::from_rotation_y(0.24 * sample(seed + 510) - 0.12);
            cottage(&mut quay.child(at, yaw, 0.82 + sample(seed + 314) * 0.31), seed);
        }
        if tier < 2 - district % 2 {
            for j in 0..10 {
                let step = j as f32;
                quay.add(
                    vec3(4. + 5.5 * tier as f32, y + step * 0.5, z + 4. - step * 0.94),
                    vec3(3., 1., 1.1),
                    0xdeae79,
                );
            }
        }
    }
    for (x, length) in [(-52., 20.), (-27., 14.), (2., 31.), (36., 22.), (55., 14.)] {
        quay.add(vec3(x, 2., 6. + length * 0.5), vec3(4.5, 0.72, length), 0x956143);
        for j in 0..=(length / 4.) as i32 {
            for side in [-1., 1.] {
                let post = vec3(x + side * 2., 1., 7. + j as f32 * 4.);
                quay.add(post, vec3(0.58, 5., 0.58), 0x4b3341);
                if j % 3 == 0 {
                    quay.add(post + Vec3::Y * 2.9, vec3(0.71, 0.94, 0.71), 0xffc549);
                }
            }
        }
    }
    if district == 0 {
        for j in 0..14 {
            let k = j as f32;
            let step = vec3(2., 2.5 + k * 0.9, 12. + k * 1.3);
            quay.add(step, vec3(3.9, 1.1, 1.5), 0xb78356);
            if j % 3 == 0 {
                for side in [-1., 1.] {
                    quay.add(
                        vec3(2. + side * 1.7, step.y * 0.5, step.z),
                        vec3(0.52, step.y + 2., 0.52),
                        0x4b3341,
                    );
                }
            }
        }
    } else {
        let mut crane = quay.child(vec3(2., 2., 26.), Quat::from_rotation_y(district as f32), 1.);
        crane.add(Vec3::Y * 6., vec3(1., 12., 1.), 0x503339);
        crane.add(vec3(3., 11., 0.), vec3(13., 0.9, 1.), 0xb9773f);
        crane.turn(vec3(3., 8., 0.), vec3(0.7, 8., 0.7), Quat::from_rotation_z(-0.77), 0x6a4834);
        crane.add(vec3(8., 8., 0.), vec3(0.12, 6., 0.12), 0x251d31);
        crane.add(vec3(8., 4., 0.), Vec3::splat(2.4), 0xaf723e);
    }
    for (x, z, yaw, paint) in [
        (-46., 19., 0.14, 0x239c9d),
        (-33., 14., -0.07, 0xb93036),
        (30., 19., 0.19, 0xc36a27),
        (42., 15., -0.11, 0x277686),
    ] {
        let mut skiff = quay.child(vec3(x, 0., z), Quat::from_rotation_y(yaw), 1.);
        skiff.add(Vec3::ZERO, vec3(3.9, 0.83, 8.), 0x4b3341);
        for side in [-1., 1.] {
            skiff.add(vec3(1.7 * side, 0.84, 0.), vec3(0.51, 1.12, 8.), paint);
            skiff.add(vec3(0., 0.84, 3.8 * side), vec3(3.7, 1.12, 0.46), paint);
            skiff.add(vec3(0., 1., 1.83 * side), vec3(3.45, 0.31, 0.99), 0xf0ac62);
            skiff.turn(
                vec3(0.88 * side, 1.28, 0.),
                vec3(0.19, 0.16, 6.7),
                Quat::from_rotation_y(0.13 * side),
                0xebcc94,
            );
        }
    }
}

// Bake the same amber air into everything along the shore, including the
// shaded faces of cabins, tree trunks and skerries. The high ridges rise
// above the lake haze and retain their own backlighting.
pub(super) fn finish(stone: Batch) -> Mesh {
    let mut mesh = stone.finish();
    let Some(VertexAttributeValues::Float32x4(mut colors)) = mesh.remove_attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        unreachable!("Batch stores linear RGBA colors")
    };
    let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
    let amber = Vec4::from(tint(0xffb560, 1.));
    let sun = Vec2::from_angle(sky::BREAKWATER_AZIMUTH);
    for (&[x, y, z], color) in points.iter().zip(&mut colors) {
        let distance = vec2(x, z).length();

        let alignment = vec2(x, z).normalize_or_zero().dot(sun);
        let ridge = ease((distance - 125.) / 130.) * ease((y - SEA_LEVEL) / 42.);
        let shadow = ridge * ease(alignment);
        let gold = ridge * ease(-alignment);
        // A shared layer of valley haze lifts the darks progressively,
        // without tinting individual trees separately from their hillside.
        let depth = ease((distance - 94.) / 254.);
        let low = 1. - 0.94 * ease((y - SEA_LEVEL) / 137.);
        let haze = depth * low * (0.37 + 0.22 * ease(alignment));
        let cast = Vec4::ONE - shadow * vec4(0.86, 0.8, 0.54, 0.) + gold * vec4(0.62, 0.41, 0.03, 0.);
        *color = (Vec4::from(*color) * cast).lerp(amber, haze).to_array();
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh
}

pub(super) fn landscape(stone: &mut Batch, mist: &mut Batch) {
    let sea = |x, z| vec3(x, SEA_LEVEL, z);
    let ports = ports();
    watershed(stone);
    coastline(stone, mist, &ports);
    for (x, z, rx, h, rz, yaw) in [
        (-153., -30., 39., 23., 89., 0.12),
        (104., -119., 52., 20., 23., -0.64),
        (-64., -145., 41., 14., 17., 0.43),
        (79., 128., 60., 27., 32., 0.55),
        (23., 175., 30., 16., 16., -0.34),
        (-146., 96., 49., 24., 16., -0.73),
        (163., -64., 23., 14., 46., -0.16),
    ] {
        headland(stone, &ports, sea(x, z), vec3(rx, h, rz), yaw, (x + 224.) as u32);
    }
    for (district, port) in ports.iter().enumerate() {
        harbor(Part::new(stone, port.origin, port.rot, port.scale), district as u32);
    }
    let mut arch = Part::new(stone, sea(152., 12.), Quat::from_rotation_y(-1.72), 1.);
    for (x, h, r) in [(-46., 38., 22.), (47., 53., 26.), (72., 21., 19.)] {
        skerry(&mut arch.child(Vec3::X * x, Quat::IDENTITY, 1.), (x + 60.) as u32, h, r);
    }
    for i in 0..21 {
        let x = (i as f32 - 10.) * 4.;
        let a = (1. - (x / 40.).powi(2)).sqrt();
        let base = 32. * a + 3. * sample(i + 8) - 2.;
        let top = 43. + x * 0.17 + 5. * sample(i + 73);
        let center = vec3(x, base, 2. * (x * 0.12).sin());
        let depth = 11. + 6. * sample(i + 25);
        for (lo, hi, color) in
            [(0., 3., 0x473347), (3., top - base, 0x745657), (top - base, top - base + 1., 0x896a57)]
        {
            arch.add(center + Vec3::Y * ((hi + lo) * 0.5), vec3(4.1, hi - lo, depth), color);
        }
        arch.add(center + Vec3::Y * (top - base + 1.5), vec3(4.1, 1., depth - 0.4), 0x586840);
        for side in [-1., 1.] {
            let foot = arch.pos + arch.rot * (center + Vec3::Z * side * depth * 0.47);
            let k = i * 29 + u32::from(side > 0.);
            let h = top - base;
            mound(arch.mesh, foot + Vec3::Y * h * 0.31, vec3(3.2, h * 0.7, 3.), k, 0x684d50);
            mound(arch.mesh, foot + Vec3::Y * h, vec3(3., 2.6, 3.), k, 0x56633b);
            if sample(k) > 0.57 {
                fir(arch.mesh, foot + Vec3::Y * (h + 1.), k, tint(0x56633b, 1.));
            }
        }
    }

    let beacon = sea(-94., -26.);
    let mut point = Part::new(stone, beacon, Quat::IDENTITY, 1.);
    skerry(&mut point, 83, 16., 21.);
    lighthouse(&mut point.child(Vec3::Y * 15., Quat::from_rotation_y(1.3), 1.));
    let lamp = beacon + Vec3::Y * 44.5;
    for radius in [9., 20., 33.] {
        haze(mist, lamp + Vec3::X * 4., radius, radius, 0xffc460);
    }
    // A fan of light falls away into the spray above the channel.
    let mut core = tint(0xffee87, 1.);
    core[3] = 0.35;
    let mut edge = tint(0xff8953, 1.);
    edge[3] = 0.;
    let beam = vec3(0.52, -0.07, -0.85).normalize();
    for axis in [Vec3::Y, beam.cross(Vec3::Y)] {
        let end = lamp + beam * 68.;
        mist.quad(
            [lamp - axis, lamp + axis, end + axis * 10., end - axis * 10.],
            Vec3::Y,
            [core, core, edge, edge],
            0,
        );
    }
    // A wreck on the shoals, listing towards the outer reef.
    let mut reef = Part::new(stone, sea(-55., 114.), Quat::from_rotation_y(0.53), 1.);
    skerry(&mut reef, 221, 12., 15.);
    let mut wreck = reef.child(vec3(15., 0., -7.), Quat::from_rotation_z(-0.49), 1.);
    for j in 0..7 {
        let y = j as f32;
        wreck.add(
            Vec3::Y * (y - 2.),
            vec3(16. + y * 1.8, 1., 6. + y),
            if j == 6 { 0xbc7443 } else { 0x5c3740 },
        );
    }
    wreck.add(Vec3::Y * 15., vec3(0.93, 24., 0.93), 0x472d3c);
    wreck.add(vec3(0., 21., -0.5), vec3(17., 0.68, 0.68), 0x472d3c);
    // Keep the entire canvas forward of the mast, even at the slack hem.
    let point = |i: i32, j: i32| {
        let u = i as f32 / 8. - 1.;
        let v = j as f32 / 12.;
        let bow = (PI * v).sin() * (2.1 - u * u);
        let fold = (u * 12. + v * 1.7).sin();
        let local = vec3(u * (7.5 - v), 21. - v * (9.5 + u * u), -0.63 - bow * (1. + 0.11 * fold));
        (wreck.pos + wreck.rot * local, 0.84 + 0.15 * fold + 0.1 * v)
    };
    for i in 0..16 {
        for j in 0..12 {
            let paint = match j {
                1 | 9 => 0xfff1c8,
                11 => 0x16385c,
                _ => 0x079eb9,
            };
            let panel = [point(i, j), point(i + 1, j), point(i + 1, j + 1), point(i, j + 1)];
            let mut corners = panel.map(|(p, _)| p);
            let mut colors = panel.map(|(_, k)| tint(paint, k));
            let normal = wreck.rot * Vec3::NEG_Z;
            wreck.mesh.quad(corners, normal, colors, 0);
            corners.reverse();
            colors.reverse();
            wreck.mesh.quad(corners, -normal, colors, 0);
        }
    }
    for i in 0..96 {
        let z = -78. - sample(i + 21) * 98.;
        let x = -0.15 * z + (sample(i + 278) - 0.5) * 26.;
        let color = if i % 4 == 0 { 0xffefaf } else { 0xff9563 };
        stone.cube(
            sea(x, z) + Vec3::Y * (0.14 + 0.03 * sample(i + 118)),
            vec3(1. + 6. * sample(i + 51), 0.05, 0.44),
            color,
        );
    }
}
