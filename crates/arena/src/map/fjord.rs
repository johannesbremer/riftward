//! Fjord. Two glacial channels separate the main field from elevated coast paths.
use crate::{
    Team,
    world::{Block, Terrain},
};
use glam::ivec3;

pub(super) fn build(w: &mut Terrain, team: Team) {
    use Block::{Basalt, Beam, Lamp, Plank, Stone, Turf, Water};
    let side = team.sign();
    let mut put = |x, y, z, block| w.populate(ivec3(side * (26 + x), y, side * z), block);

    for x in 0_i32..=54 {
        for z in -34_i32..=34 {
            let coast = z.abs();
            // Flare the mouth just beyond the footbridge. The deep plunge
            // pool feeds a continuous curtain across the entire cliff face.
            let channel = x < 42 && (14..=if x < 5 { 19 } else { 18 }).contains(&coast);
            if channel && x < 2 {
                for y in 0..=7 {
                    put(x, y, z, Water);
                }
                continue;
            }

            // The outer shores taper toward the ends. Keep the two front
            // promontories long enough to launch bridges from either flank.
            let rough = ((x * 37 + z * 13 + x * z * 3).rem_euclid(17) - 8) / 3;
            let edge = (34 - coast).min(54 - x).min(x + 1);
            if coast > 12 && (edge < rough || coast > 24 + x.min(10) - rough) {
                continue;
            }

            let mut height = 8;
            if channel {
                height = 4;
            } else if coast >= 20 {
                // Three walkable ramps on each bank leading up to the shelf.
                let ramp = (x - 6).abs().min((x - 21).abs()).min((x - 36).abs());
                height = height.max(8 + (coast - 24).min(ramp).clamp(0, 4));
            }
            let bottom = (5 - edge / 2 + rough).clamp(1, height);
            // The tidewater cliffs meet the submerged moraine inside the overhang.
            for y in if edge > 3 { 0 } else { bottom }..=height {
                let block = if y == height && !channel {
                    Turf
                } else if y < 5 || (y + x / 4 + z / 5).rem_euclid(11) < 2 {
                    Basalt
                } else {
                    Stone
                };
                put(x, y, z, block);
            }
            if channel {
                for y in 5..=7 {
                    put(x, y, z, Water);
                }
            }
        }
    }

    for bank in [-1, 1] {
        for span in [6, 21, 36] {
            for x in span - 1..=span + 1 {
                for z in 13..=19 {
                    put(x, 8, bank * z, Plank);
                }
            }
            // Mark both landings with paired lantern posts for cover.
            for x in [span - 2, span + 2] {
                for z in [13, 19] {
                    for y in 9..=11 {
                        put(x, y, bank * z, Beam);
                    }
                    put(x, 12, bank * z, Lamp);
                    put(x, 13, bank * z, team.block());
                }
            }
        }
    }
}
