//! World-space silhouettes between the playfield and the sky.
use super::{Batch, GOLD, INK, PALE, Part, sky::sample, tint};
use bevy::prelude::*;
use rift_arena::Arena::{self, *};
use std::f32::consts::{PI, TAU};

mod breakwater;
mod caldera;
mod fjord;
mod olympus;
pub use olympus::statue_clouds;

fn disc(p: &mut Part, y: f32, r: f32, h: f32, c: u32) {
    for i in 0..4 {
        p.turn(Vec3::Y * y, vec3(2. * r, h, 0.83 * r), Quat::from_rotation_y(i as f32 * PI / 4.), c);
    }
}

fn mushroom(p: &mut Part, col: u32) {
    p.add(vec3(0., 4., 0.), vec3(2.5, 8., 2.5), 0xffe6b9);
    disc(p, 7., 4.7, 1., 0xffb378);
    disc(p, 8.5, 5.3, 2., col);
    disc(p, 10., 4., 1.2, col);
    disc(p, 11., 2.5, 1., col);
    for i in 0..8 {
        let a = i as f32 * PI / 4.;
        p.add(vec3(5.2 * a.cos(), 8.7, 5.2 * a.sin()), Vec3::splat(1.35), PALE);
    }
    for x in [-1.4, 1.4] {
        p.add(vec3(x, 11.55, 0.), vec3(1.2, 0.4, 1.2), PALE);
    }
}

fn tentacle(p: &mut Part) {
    for i in 0..23 {
        let t = i as f32 / 22.;
        let a = t * t * 4.1;
        let r = 3.7 * (1. - t) + 0.4;
        let pos = vec3(6. * (1. - a.cos()), t * 16. + a.sin() * 7., 0.);
        p.add(pos, vec3(r * 2., 2.4, r * 2.), if i % 3 == 0 { 0x993f76 } else { 0x79355f });
        p.add(pos + Vec3::Z * r, Vec3::splat(r * 0.55), 0xffab86);
    }
}

fn palette(arena: Arena) -> (u32, u32, u32, u32) {
    match arena {
        Sunvault => (0xe48e38, 0x985139, 0x25988f, 0xffcb76),
        Breakwater => (0x855570, 0x453055, 0xffba70, 0xffab8d),
        Crags => (0x6ab45c, 0x325761, 0xed4773, 0x95ead3),
        Fjord => (0xabeaff, 0x284372, 0x47e3ff, 0x759cde),
        Caldera => (0x943750, 0x412033, 0xff8829, 0xff6345),
        Spires => (0x7546a4, 0x352356, 0x59dbe9, 0xb965e3),
        Highlands => (0xb45077, 0x53304e, 0xffb3bc, 0xfa98bd),
        Summit => (0x79c4bc, 0x577da5, 0xffda73, 0xceeaff),
    }
}

fn garden(p: &mut Part, arena: Arena, seed: u32, main: bool) {
    let (top, base, accent, _) = palette(arena);
    if arena == Breakwater {
        tentacle(p);
        for i in 0..42 {
            let rot = Quat::from_rotation_y(i as f32 * 2.4);
            let r = 4.5 + sample(seed + i) * 4.;
            p.turn(
                rot * vec3(r, 0.12, 0.),
                vec3(0.47, 0.08, 1.8),
                rot,
                if i % 3 == 0 { 0xc3ffff } else { 0x71dcd6 },
            );
        }
        return;
    }
    let radius = if main { 9. } else { 5. };
    for j in 0..6 {
        let r = radius * (1. - j as f32 * 0.15);
        let y = -1. - j as f32 * 2.;
        let c = match j {
            0 => top,
            1 => accent,
            _ => base,
        };
        p.add(Vec3::Y * y, vec3(r * 2., 2., r * 1.42), c);
        p.add(Vec3::Y * y, vec3(r * 1.42, 2., r * 2.), c);
    }
    for i in 1..=7 {
        let a = i as f32 * 2.4;
        let h = 2. + sample(seed + i) * 11.;
        let offset = vec3(a.cos(), 0., a.sin()) * radius * 0.8;
        p.add(offset - Vec3::Y * (h / 2. + 2.), vec3(0.48, h, 0.48), base);
        p.add(offset - Vec3::Y * (h + 2.), Vec3::splat(1.), accent);
    }
    if arena == Summit {
        olympus::grove(p);
        return;
    }
    if main && arena == Crags {
        mushroom(&mut p.child(vec3(-2., 0., 0.), Quat::from_rotation_z(0.14), 1.52), accent);
        mushroom(&mut p.child(vec3(4., 0., 3.), Quat::from_rotation_z(-0.2), 0.8), 0x9146cf);
    } else {
        // Guardians and their satellite gardens share a palette, not a silhouette.
        for j in 0..5 {
            let angle = j as f32 * 2.4;
            let h = 3. + sample(seed + j) * 6.;
            let pivot = vec3(angle.cos() * 3., 0., angle.sin() * 3.);
            let mut sprig = p.child(pivot, Quat::from_rotation_z(angle.cos() * 0.32), h / 7.);
            if matches!(arena, Highlands | Crags) {
                sprig.add(Vec3::Y * 3., vec3(0.55, 6., 0.55), 0x43786b);
                for i in 0..5 {
                    let q = Quat::from_rotation_z(i as f32 * TAU / 5.);
                    sprig.turn(
                        Vec3::Y * 6. + q * Vec3::Y * 1.55,
                        vec3(1.7, 2., 0.7),
                        q,
                        if j % 2 == 0 { accent } else { PALE },
                    );
                }
                sprig.add(Vec3::Y * 6., Vec3::splat(1.9), GOLD);
            } else {
                sprig.add(Vec3::Y * 3., vec3(1.9, 6., 1.9), accent);
                sprig.add(Vec3::Y * 6.4, Vec3::splat(1.35), PALE);
            }
        }
    }
}

fn haze(m: &mut Batch, pos: Vec3, width: f32, height: f32, paint: u32) {
    // Fade on all four sides so overlapping wisps do not form hard edges.
    let mut center = tint(paint, 1.);
    center[3] = 0.16;
    let mut rim = center;
    rim[3] = 0.;
    let right = pos.cross(Vec3::Y).normalize() * width;
    let up = if pos.y < -10. { Vec3::Y.cross(right).normalize() } else { Vec3::Y };
    for i in 0..12 {
        let at = |n: i32| {
            let a = n as f32 * TAU / 12.;
            pos + right * a.cos() + up * height * a.sin()
        };
        m.quad([pos, at(i), at(i + 1), pos], Vec3::Y, [center, rim, rim, center], 0);
    }
}

fn festoon(m: &mut Batch, start: Vec3, end: Vec3, accent: u32) {
    let mut last = start;
    for i in 1..=24 {
        let t = i as f32 / 24.;
        let next = start.lerp(end, t) - Vec3::Y * (34. * t * (1. - t));
        let span = next - last;
        m.rotated(
            last + span * 0.5,
            vec3(span.length() + 0.1, 0.19, 0.19),
            Quat::from_rotation_arc(Vec3::X, span.normalize()),
            0x583855,
        );
        if i % 3 == 0 && i < 24 {
            m.cube(next - Vec3::Y * 0.5, vec3(0.17, 1., 0.17), GOLD);
            m.cube(next - Vec3::Y * 1.5, vec3(0.95, 1.35, 0.95), if i % 2 == 0 { accent } else { PALE });
            m.cube(next - Vec3::Y * 2.28, vec3(0.6, 0.22, 0.6), GOLD);
        }
        last = next;
    }
}

pub fn landscape(arena: Arena) -> (Mesh, Mesh) {
    let mut stone = Batch::default();
    let mut mist = Batch::default();
    let b = arena.bounds().as_vec3();
    let (_, base, accent, fog) = palette(arena);
    let sea = arena == Breakwater;
    if arena == Caldera {
        caldera::landscape(&mut stone);
        return (stone.finish(), mist.finish());
    }
    if arena == Fjord {
        fjord::landscape(&mut stone, &mut mist);
        return (stone.finish(), mist.finish());
    }
    if sea {
        breakwater::landscape(&mut stone, &mut mist);
    }
    if arena == Summit {
        olympus::landscape(&mut stone);
    }
    let height = match arena {
        Highlands => 32.,
        Spires => 19.,
        Breakwater => rift_arena::SEA_LEVEL,
        _ => 8.,
    };
    for (edge, normal) in [Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X].into_iter().enumerate() {
        let along = Vec3::Y.cross(normal);
        let extent = b.dot(along.abs());
        let limit = b.dot(normal.abs());
        let count = if arena == Summit { 2 } else { (extent / 21.).ceil() as u32 };
        let mut previous = None;
        for i in 0..count {
            let seed = 100 * edge as u32 + i + 31;
            let main = arena != Summit && if edge < 2 { i == count / 4 } else { sea && i == count / 2 };
            let x = match (arena, edge) {
                // Leave the wreck and lighthouse shoals clear.
                (Breakwater, 0) => -8.,
                (Breakwater, 3) => 20.,
                _ => (i as f32 + 0.5) * 2. * extent / count as f32 - extent,
            };
            if main && matches!(arena, Spires | Highlands) || (sea && !main) {
                previous = None;
                continue;
            }
            let y = if sea {
                height
            } else if arena == Summit {
                if edge < 2 && i == 0 { -18. } else { 55. + sample(seed) * 36. }
            } else if main {
                height + sample(seed) * 31.
            } else {
                height + sample(seed) * 39. - 18.
            };
            let depth = if sea {
                25.
            } else if main {
                43.
            } else {
                33. + sample(seed + 9) * 35.
            };
            let pos = normal * (limit + depth) + along * x + Vec3::Y * y;
            let scale = if main { 1.24 + sample(seed + 87) * 0.62 } else { 0.6 + sample(seed + 46) * 0.42 };
            let facing = Quat::from_rotation_y((-normal.x).atan2(-normal.z) + sample(seed + 43) * 0.6 - 0.3);
            if !sea && arena != Summit {
                if let Some(start) = previous.take() {
                    festoon(&mut stone, start, pos, accent);
                } else {
                    previous = Some(pos);
                }
            } else {
                previous = None;
            }
            garden(&mut Part::new(&mut stone, pos, facing, scale), arena, seed, main);
            haze(
                &mut mist,
                pos - normal * 9. - Vec3::Y * if sea { 0. } else { 9. },
                44.,
                if sea { 4. } else { 14. },
                fog,
            );
            if sea || arena == Summit {
                continue;
            }
            for j in 0..4 {
                let s = seed * 13 + j;
                let r = 0.6 + sample(s + 9) * 2.1;
                let center = pos - normal * (14. + sample(s) * 15.) + along * (sample(s + 61) - 0.5) * 36.
                    - Vec3::Y * (9. + sample(s + 19) * 29.);
                stone.rotated(
                    center,
                    vec3(1., 1.6, 1.) * r,
                    Quat::from_rotation_y(x),
                    if j == 0 { accent } else { base },
                );
            }
        }
        if sea {
            continue;
        }
        // Low clouds also extend under the bridge lanes.
        for i in 1..=12 {
            let x = (sample(i + edge as u32 * 26) - 0.5) * extent * 2.;
            let y = -12. - sample(i + 39) * 23.;
            haze(
                &mut mist,
                normal * (limit * 0.7 + sample(i) * 23.) + along * x + Vec3::Y * y,
                38.,
                27.,
                fog,
            );
        }
    }
    let mesh = if sea { breakwater::finish(stone) } else { stone.finish() };
    (mesh, mist.finish())
}

pub fn birds(mesh: &mut Batch, arena: Arena, time: f32) {
    if !matches!(arena, Crags | Breakwater | Summit) {
        return;
    }
    let b = arena.bounds().as_vec3();
    for (flock, count, period) in [(0., 7, 126.), (1., 5, 159.)] {
        let phase = time * TAU / period + flock * 2.8 - 0.62;
        let orbit = |a: f32| {
            let r = 1. + 0.13 * (3. * a + flock).sin() + 0.06 * (5. * a).cos();
            vec3(
                (b.x * 0.69 + 52.) * r * a.cos(),
                b.y + 46. + 19. * flock + 10. * (2. * a).sin() + 5. * (5. * a).cos(),
                (b.z * 0.74 + 64.) * r * a.sin(),
            )
        };
        let direction = orbit(phase + 0.01) - orbit(phase - 0.01);
        let heading = Quat::from_rotation_y((-direction.z).atan2(direction.x))
            * Quat::from_rotation_z(direction.y.atan2(direction.xz().length()));
        for i in 0..count {
            let seed = i + 17 * flock as u32;
            let rank = i as f32 - (count - 1) as f32 * 0.5;
            let drift = time * 0.38 + sample(seed + 11) * TAU;
            let offset = vec3(
                -rank.abs() * 5. + drift.sin() * 1.6,
                drift.cos() * 1.7 + 2. * sample(seed + 39),
                rank * 6.2 + (drift * 0.73).sin(),
            );
            let bank = Quat::from_rotation_x(0.17 + 0.13 * (phase * 3.).sin() + 0.07 * drift.sin());
            let mut bird = Part::new(
                mesh,
                orbit(phase) + heading * offset,
                heading * bank,
                0.68 + 0.22 * sample(seed + 6),
            );
            let beat = time * (4.8 + sample(seed + 9) * 1.3) + sample(seed + 2) * TAU;
            let stroke = (0.72 + 0.55 * (drift * 1.8).cos()).min(1.);
            bird.add(Vec3::ZERO, vec3(2., 0.34, 0.42), INK);
            bird.add(vec3(0.92, 0.14, 0.), vec3(0.55, 0.37, 0.37), INK);
            bird.add(vec3(-1., 0., 0.), vec3(0.63, 0.12, 0.79), INK);
            for side in [-1., 1.] {
                let wing = Quat::from_rotation_x(side * (beat.sin() * stroke * 0.74 - 0.16));
                let tip = Quat::from_rotation_x(side * ((beat - 0.76).sin() * stroke * 0.95 + 0.18));
                let elbow = wing * vec3(0., 0., side * 1.8);
                bird.turn(elbow * 0.5, vec3(0.96, 0.17, 1.8), wing, INK);
                bird.turn(elbow + tip * vec3(-0.19, 0., side * 0.73), vec3(0.59, 0.13, 1.46), tip, INK);
            }
        }
    }
}

pub fn wildlife(mesh: &mut Batch, arena: Arena, time: f32) {
    if arena == Caldera {
        caldera::drips(mesh, time);
    }
    let bounds = arena.bounds().as_vec3();
    let (_, _, accent, _) = palette(arena);
    let high = match arena {
        Highlands => 42.,
        Breakwater => 32.,
        _ => 24.,
    };
    for i in 0..12 {
        let sign = if i % 2 == 0 { 1. } else { -1. };
        let t = time * (0.09 + 0.03 * sample(i)) + i as f32 * 2.4;
        let pos = vec3(
            bounds.x * 0.85 * t.sin(),
            high + 4. * (t * 3.).sin() + i as f32 * 0.85,
            sign * (bounds.z + 20. + 9. * t.cos()),
        );
        let yaw = Quat::from_rotation_y((sign * 9. * t.sin()).atan2(bounds.x * 0.85 * t.cos()));
        let mut animal = Part::new(mesh, pos, yaw, 0.65 + sample(i + 35) * 0.85);
        let beat = (time * 2.4 + i as f32).sin();
        for j in 1..=7 {
            let age = (time * 0.8 + j as f32 / 7.).fract();
            let size = 0.22 * (1. - age);
            animal.add(
                vec3(-1.5 - 5. * age, (age * 7. + t).sin() * 0.55, beat * age),
                Vec3::splat(size),
                accent,
            );
        }
        if matches!(arena, Crags | Highlands | Caldera | Sunvault | Summit) {
            animal.add(Vec3::ZERO, vec3(2., 0.28, 0.3), INK);
            for s in [-1., 1.] {
                let wing = Quat::from_rotation_x(s * (beat * 0.9 - 0.3));
                for (x, w, c) in [(0.55, 1.9, accent), (-0.7, 1.3, GOLD)] {
                    animal.turn(wing * vec3(x, 0., s * w * 0.5), vec3(1.18, 0.2, w), wing, c);
                }
            }
        } else {
            // Flying koi bank along the perimeter, with a hinged tail and paired fins.
            animal.add(Vec3::ZERO, vec3(3.9, 1.55, 1.5), PALE);
            animal.add(vec3(0.36, 0.48, 0.), vec3(1.25, 0.86, 1.59), accent);
            animal.add(vec3(-1.85, 0., 0.), vec3(1.3, 1., 1.), PALE);
            let mut tail = animal.child(vec3(-2.4, 0., 0.), Quat::from_rotation_y(beat * 0.64), 1.);
            for s in [-1., 1.] {
                tail.turn(
                    vec3(-0.75, s * 0.42, 0.),
                    vec3(1.8, 0.5, 0.25),
                    Quat::from_rotation_z(-s * 0.46),
                    accent,
                );
            }
            for s in [-1., 1.] {
                animal.add(vec3(1.38, 0.25, s * 0.78), Vec3::splat(0.27), INK);
                animal.turn(
                    vec3(-0.15, -0.3, s * 1.),
                    vec3(1.24, 0.18, 1.1),
                    Quat::from_rotation_x(s * beat * 0.4),
                    GOLD,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    fn outside(arena: Arena, mesh: Mesh) {
        let Some(VertexAttributeValues::Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("missing geometry")
        };
        let b = arena.bounds().as_vec3();
        for &[x, y, z] in vertices {
            assert!(
                ((matches!(arena, Fjord | Caldera) && y < 0.) || (arena == Caldera && y > b.y))
                    || x.abs() > b.x
                    || z.abs() > b.z,
                "{arena:?} at {x},{z}"
            );
        }
    }

    #[test]
    fn flocks_circle_above_build_height_and_beat_their_wings() {
        for arena in [Crags, Breakwater, Summit] {
            let flock = |time| {
                let mut mesh = Batch::default();
                birds(&mut mesh, arena, time);
                let mesh = mesh.finish();
                let vertices = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
                assert!(vertices.iter().all(|v| v[1] > arena.bounds().y as f32 + 20.));
                // First bird's body and wing tip, independent of world translation.
                let body = Vec3::from(vertices[0]);
                (body, Vec3::from(vertices[4 * 24]) - body)
            };
            let (start, wing) = flock(0.);
            assert!(wing.distance(flock(0.35).1) > 0.3);
            assert!(start.xz().dot(flock(63.).0.xz()) < 0.);
        }
    }

    #[test]
    fn landmarks_and_creatures_leave_all_build_lanes_clear() {
        for arena in Arena::ALL {
            let (landmarks, _) = landscape(arena);
            outside(arena, landmarks);
            for tick in 0..16 {
                let mut mesh = Batch::default();
                wildlife(&mut mesh, arena, tick as f32 * 3.1);

                outside(arena, mesh.finish());
            }
        }
    }
}
