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
    let colors = [0x130f1b, 0x261726, 0x561c23, 0xdc2705, 0xff6304, 0xffb019, 0xffef92]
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
                // Keep a molten pool where each fall breaks through the crust.
                let mut impact = 0_f32;
                for &(x, z, r) in &VENTS {
                    if r > 1. {
                        impact = impact.max(1. - p.distance_squared(vec2(x, z)) / (3. * r).powi(2));
                    }
                }
                let heat = (0.88 + 4.8 * impact + 1.9 * melt + 0.51 * grain + 2.4 * crack + 3.35 * fold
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
    // Leave room for the splash fan, including the flared column foot.
    if VENTS.iter().any(|&(x, z, r)| r > 1. && pos.xz().distance(vec2(x, z)) < 2.5 * r + 1.6 * radius) {
        return;
    }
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
        let shades = [tint(0xff9a22, 1.), tint(0xb4300b, k), tint(0x2d2330, k), tint(0x422934, k)];
        for j in 0..3 {
            mesh.quad(
                [a[j], a[j + 1], b[j + 1], b[j]],
                Vec3::Y,
                [shades[j], shades[j + 1], shades[j + 1], shades[j]],
                0,
            );
        }
        let center = pos + Vec3::Y * height;
        mesh.quad([center, b[3], a[3], center], Vec3::Y, [tint(0x372331, k); 4], 0);
    }
}

// The wall and roof share a ring at the spring of the vault.
const SECTORS: usize = 768;
const ROWS: usize = 81;
const ARCH: usize = 36;
const SPAN: Vec2 = vec2(191., 167.);

fn roof(p: Vec2) -> f32 {
    let r = (p / SPAN).length().min(1.);
    118. + (1. - r * r).sqrt() * 58.
        + 27. * turbulence(p * 0.011 + 15.)
        + 8. * turbulence(p * 0.026)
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
    let alcove = (0.36 + 0.64 * turbulence(edge * 0.016 + t)).max(0.);
    let p = edge + edge.normalize() * (relief + 94. * alcove * (PI * t).sin().powi(2));
    let y = (LAKE - 5.).lerp(roof(edge), t) + 2. * strata;
    vec3(p.x, y, p.y)
}

// Project the lake and the nearest lava columns onto the fractured rock.
// All coordinates are in world space so the lighting stays fixed as we move.
fn basalt(p: Vec3, n: Vec3, grain: f32) -> [f32; 4] {
    let patch = turbulence(p.xz() * 0.039 + vec2(0.018, 0.041) * p.y);
    let rough = turbulence(p.xy() * 0.19 + p.z * 0.13);
    let mineral = (0.28 + 0.57 * patch + 0.25 * rough).clamp(0., 1.);
    let ambient = (0.38 + 0.32 * n.x - 0.17 * n.z + 0.21 * grain).max(0.12);
    let base = Vec4::from(tint(0x211c33, ambient)).lerp(tint(0x532a36, ambient).into(), mineral);
    let facing = n.dot((vec3(0., LAKE, 0.) - p).normalize_or_zero()).max(0.);
    let height = (p.y - LAKE).max(0.);
    let mut glow = (0.12 + 0.88 * facing) * (0.65 + 0.55 * grain) * (-height / 42.).exp();
    for &(x, z, r) in &VENTS {
        if r < 1. {
            continue;
        }
        let delta = vec3(x - p.x, (p.y.min(66.) - p.y) * 1.6, z - p.z);
        let d2 = delta.length_squared();
        glow += (0.035 + n.dot(delta.normalize_or_zero()).max(0.)) * r * 0.37 / (1. + d2 / 480.);
    }
    let crack = (1. - (patch + rough * 0.23).abs() * 22.).max(0.).powi(2)
        * (turbulence(p.zy() * 0.035 + p.x * 0.02) - 0.25).max(0.);
    let heat = 0.65 * (-height / 4.).exp() + 0.26 * glow + crack;
    (base + vec4(1., 0.105, 0.012, 0.) * heat * (0.62 + 0.38 * rough)).to_array()
}

// Sweep a broken, fluted cross section along each rock bridge or buttress.
fn ridge(mesh: &mut Batch, seed: u32, path: impl Fn(f32) -> (Vec3, f32)) {
    const SIDES: usize = 44;
    const STEPS: usize = 76;
    let mut points = Vec::with_capacity(SIDES * (STEPS + 1));
    for j in 0..=STEPS {
        let t = j as f32 / STEPS as f32;
        let (center, r) = path(t);
        let tangent = (path(t + 0.002).0 - path(t - 0.002).0).normalize();
        let u = tangent.cross(Vec3::Z).normalize();
        let v = tangent.cross(u);
        for k in 0..SIDES {
            let a = TAU * k as f32 / SIDES as f32;
            let unit = u * a.cos() + v * a.sin();
            let q = unit.xy() + unit.z * vec2(0.5, -0.7);
            let rib = turbulence(q * 3.1 + vec2(t * 4., seed as f32));
            let chip = turbulence(q * 9. + vec2(seed as f32, t * 18.));
            let d = 1. + 0.25 * rib + 0.12 * chip + 0.10 * (sample(seed + (j * SIDES + k) as u32) - 0.5);
            points.push(center + unit * r * d);
        }
    }
    let at = |j: usize, k: usize| points[j * SIDES + k % SIDES];
    let vertices = (0..=STEPS).flat_map(|j| {
        (0..SIDES).map(move |k| {
            let p = at(j, k);
            let around = at(j, k + 1) - at(j, k + SIDES - 1);
            let along = at((j + 1).min(STEPS), k) - at(j.saturating_sub(1), k);
            let n = around.cross(along).normalize_or_zero();
            (p, basalt(p, n, sample(seed + (j * SIDES + k) as u32)))
        })
    });
    let indices = (0..STEPS).flat_map(|j| {
        (0..SIDES).flat_map(move |k| {
            let a = (j * SIDES + k) as u16;
            let b = (j * SIDES + (k + 1) % SIDES) as u16;
            let c = a + SIDES as u16;
            let d = b + SIDES as u16;
            [a, b, c, c, b, d]
        })
    });
    mesh.unlit_mesh(vertices, indices);
}

fn bridges(mesh: &mut Batch) {
    // Leave openings onto the back wall at different elevations.
    for (seed, x, z, w, h, lean) in
        [(12, -23., -108., 77., 86., 22.), (36, 104., 106., 44., 72., -8.), (51, -117., 85., 43., 114., -22.)]
    {
        ridge(mesh, seed, |t| {
            let a = PI * t;
            let p =
                vec3(x + w * a.cos() + lean * a.sin(), -37. + (h + 37.) * a.sin(), z + 13. * (a * 2.3).sin());
            let thickness =
                12. + 18. * a.cos().abs().powi(3) + 4. * (9. * a + seed as f32).sin() + 4. * (5. * a).cos();
            (p, thickness)
        });
    }
    for (seed, x, z, lean, width) in [
        (94, 126., -95., 16., 28.),
        (111, -174., -42., -26., 24.),
        (163, 171., 45., 25., 19.),
        (72, -82., -104., 14., 21.),
    ] {
        ridge(mesh, seed, |t| {
            let p = vec3(x + lean * t + 7. * (t * 7.).sin(), -28. + 245. * t, z + 11. * (t * 9.).sin());
            (p, width * (0.81 + 0.18 * (t * 17.).cos() + 0.44 * (t * PI).cos().abs()))
        });
    }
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
            (p, basalt(p, n, sample((i * ROWS + j) as u32)))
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
    bridges(stone);
    for i in 0..42 {
        let key = 8192 + i * 11;
        let a = TAU * sample(key);
        let p = vec2(a.cos(), a.sin()) * SPAN * (0.94 * sample(key + 1).sqrt());
        let length = (8. + sample(key + 2).powi(4) * 38.).min(roof(p) - 82.);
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
            tint(0x151221, k),
            tint(0x241924, k),
            tint(if hot { 0xb43916 } else { 0x42202a }, k),
            tint(if hot { CORE } else { 0x74352b }, k),
        ];
        for j in 0..3 {
            stone.quad([b[j], b[j + 1], a[j + 1], a[j]], Vec3::Y, [c[j], c[j + 1], c[j + 1], c[j]], 0);
        }
    }
    tip
}

// All molten streams fall outside the rectangular build area.
const VENTS: [(f32, f32, f32); 14] = [
    (-121., -60., 3.7),
    (-81., -57., 0.38),
    (-19., -102., 5.2),
    (3., -102., 1.4),
    (12., -54., 0.29),
    (69., -69., 0.44),
    (88., -57., 2.6),
    (136., 16., 0.44),
    (67., 59., 0.36),
    (15., 122., 3.2),
    (-42., 55., 0.43),
    (-84., 73., 0.48),
    (-144., 9., 2.2),
    (-133., 21., 0.38),
];

fn vent(i: usize) -> (Vec2, f32, f32) {
    let (x, z, r) = VENTS[i];
    let p = vec2(x, z);
    let length = if r > 1. {
        roof(p) - (33. + sample(409 + i as u32) * 49.)
    } else {
        23. + sample(409 + i as u32) * 22.
    };
    (p, length, r)
}

pub(super) fn drips(mesh: &mut Batch, time: f32) {
    for i in 0..VENTS.len() {
        let (p, len, r) = vent(i);
        let top = roof(p) - len;
        let seed = i as u32 * 157;
        // Only isolated stalactites shed individual drops.
        if r < 1. {
            for j in 0..5 {
                let phase = (time * (0.21 + 0.08 * sample(seed + j)) + sample(seed + j + 13)).fract();
                let y = top - (top - LAKE) * phase * phase;
                let w = 0.12 + 0.11 * sample(seed + j + 1);
                droplet(mesh, vec3(p.x, y, p.y), w, w + phase * 0.85);
            }
        }
        for j in 0..12 {
            let t = (time * (0.77 + sample(seed + j)) + sample(seed + j + 127)).fract();
            let a = j as f32 * 2.4;
            let d = (r + 3.) * t;
            let pos = vec3(p.x + d * a.cos(), LAKE + 0.6 + 12. * t * (1. - t) * r, p.y + d * a.sin());
            droplet(mesh, pos, 0.19 * (1. - t), 0.33 * (1. - t));
        }
    }
}

fn droplet(mesh: &mut Batch, pos: Vec3, w: f32, h: f32) {
    let rim = |i: u32| {
        let a = TAU * (i % 5) as f32 / 5.;
        pos + vec3(a.cos(), 0., a.sin()) * w
    };
    let hot = tint(CORE, 1.);
    let edge = tint(MAGMA, 1.);
    for i in 0..5 {
        mesh.quad(
            [rim(i), pos + Vec3::Y * h, rim(i + 1), pos - Vec3::Y * h * 0.6],
            Vec3::Y,
            [hot, edge, hot, edge],
            0,
        );
    }
}

fn falls(stone: &mut Batch) {
    for i in 0..VENTS.len() {
        let (p, len, r) = vent(i);
        if r <= 0.65 {
            stalactite(stone, p, len, 1901 + i as u32 * 71, true);
            continue;
        }
        let tip = vec3(p.x, roof(p) - len, p.y);
        let outward = tip.with_y(0.).normalize();
        // Start the overhang in front of the stream and bury the entire
        // first ring of lava inside it. The root extends through the wall.
        let side = outward.cross(Vec3::Y);
        let seed = 390 + i as u32;
        ridge(stone, seed, |t| {
            let depth = t * (215. + 5. * r) - 5. * r;
            let cap = ((depth + 5. * r) / (4. * r)).clamp(0., 1.).sqrt();
            let center = tip + outward * depth + Vec3::Y * (9. + 0.19 * depth) + side * (t * 13.).sin() * 4.;
            (center, cap * (3.4 * r + 28. * t + 2. * (t * 22.).sin()))
        });
        // Flank the opening with uneven basalt shoulders framing the falls.
        for sign in [-1., 1.] {
            ridge(stone, seed + if sign < 0. { 21 } else { 42 }, |t| {
                let depth = r * (-2. + 14. * t);
                let center = tip
                    + outward * depth
                    + side * sign * r * (2.6 + 1.8 * t)
                    + Vec3::Y * r * (0.5 + sign * 0.6 + 3. * t);
                (center, r * (1.7 + t) * (t * 5.).clamp(0., 1.).sqrt() * (1. - t * t))
            });
        }
        // Shared rings make a continuous surface from the lip to the pool.
        // Alpha marks the flow for the opaque basalt shader.
        const N: u16 = 32;
        let vertices = (0..N * (N + 1)).map(|k| {
            let t = (k / N) as f32 / N as f32;
            let a = TAU * (k % N) as f32 / N as f32;
            let dir = vec3(a.cos(), 0., a.sin());
            let spread = 0.58 + 0.64 * (-t * 9.).exp() + 0.86 * t.powi(6);
            let rib = 0.09 * (a * 5. + t * 7.).sin() + 0.065 * (a * 9. - t * 4.).cos();
            let center = tip.with_y((tip.y + 8.).lerp(LAKE, t));
            (center + dir * r * (spread + rib), [1., 0.22, 0.01, 0.])
        });
        let indices = (0..N * N).flat_map(|k| {
            let next = k / N * N + (k + 1) % N;
            [k, next, k + N, k + N, next, next + N]
        });
        stone.unlit_mesh(vertices, indices);
    }
}

pub(super) fn landscape(stone: &mut Batch) {
    lake(stone);
    rocks(stone);
    falls(stone);
}

fn rocks(stone: &mut Batch) {
    cavern(stone);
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
    fn lavafalls_have_clear_channels() {
        let mut batch = Batch::default();
        rocks(&mut batch);
        let mesh = batch.finish();
        let vertices = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let indices: Vec<_> = mesh.indices().unwrap().iter().collect();
        for i in 0..VENTS.len() {
            let (p, len, r) = vent(i);
            if r < 1. {
                continue;
            }
            let top = roof(p) - len;
            let mut nearest = f32::INFINITY;
            for tri in indices.as_chunks::<3>().0 {
                let [a, b, c] = tri.map(|k| Vec3::from(vertices[k]));
                let lo = a.min(b).min(c);
                let hi = a.max(b).max(c);
                if lo.y <= top && hi.y >= LAKE {
                    nearest = nearest.min(p.distance(p.clamp(lo.xz(), hi.xz())));
                }
            }
            assert!(nearest >= 2.4 * r, "rock obstructs lavafall at {p:?}, clearance {nearest}");
        }
    }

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
