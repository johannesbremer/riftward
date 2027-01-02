use glam::{IVec3, Vec3, ivec3, vec3};
use rift_arena::{
    world::{self, Block, Facing, center, iron_nodes},
    *,
};

fn tick(g: &mut Game, item: Item, keys: u16, aim: Vec3, craft: Option<Recipe>) {
    let mut cmd = Input { seq: g.state.tick + 1, keys, item, craft, ..Input::default() };
    cmd.look(aim);
    assert!(g.input(0, cmd));
    g.step();
}

fn craft(g: &mut Game, recipe: Recipe) {
    tick(g, recipe.item().unwrap_or(Item::Blade), 0, Vec3::X, Some(recipe));
}

fn hold(g: &mut Game, item: Item, keys: u16, aim: Vec3, n: usize) {
    for _ in 0..n {
        tick(g, item, keys, aim, None);
    }
}

fn mine(g: &mut Game, at: IVec3, n: usize) {
    let dir = center(at) - g.state.players[0].eye();
    hold(g, Item::Axe, key::ACTION, dir, n);
}

#[test]
fn summit_temples_have_open_approaches_and_a_roof_over_each_flag() {
    let arena = Arena::Summit;
    let world = world::Terrain::on_map(arena);
    for team in Team::ALL {
        for i in arena.flag_indices(team) {
            let at = arena.stand(i);
            assert_eq!(world.get(at - IVec3::Y * 2), Block::Anchor);
            for axis in [IVec3::X, IVec3::Z] {
                for step in -8..=8 {
                    for height in -1..=1 {
                        assert_eq!(world.get(at + axis * step + IVec3::Y * height), Block::Air);
                    }
                }
            }
            assert_eq!(world.get(at + IVec3::Y * 8), Block::Marble);
        }
    }
}

#[test]
fn summit_arcades_shade_the_ring_and_leave_the_lane_open() {
    let terrain = world::Terrain::on_map(Arena::Summit);
    for side in [-1, 1] {
        for flank in [-1, 1] {
            let at = |x, y, z| terrain.get(ivec3(side * x, y, flank * z));
            // The 45-degree section runs between columns at radii 49 and 58.
            assert_eq!(at(126, 20, 35), Block::Fluted);
            assert_eq!(at(132, 20, 41), Block::Fluted);
            assert_eq!(at(129, 27, 38), Block::Tile);
            assert_eq!(at(129, 15, 38), Block::Marble);
            for y in 16..27 {
                assert_eq!(at(129, y, 38), Block::Air);
            }
            assert_eq!(at(131, 16, 51), Block::Bark);
        }
    }
}

#[test]
fn imported_resources_use_the_original_deposits() {
    for arena in [Arena::Highlands, Arena::Summit] {
        let w = world::Terrain::on_map(arena);
        for team in Team::ALL {
            for at in arena.iron_nodes(team) {
                assert_eq!(w.get(at), Block::Iron, "{arena:?} at {at:?}");
                assert!(w.can_build(at));
            }
            let x = if arena == Arena::Highlands { 75 } else { 89 };
            let old = ivec3(team.sign() * x, arena.spawn(0).y as i32, 6);
            assert_ne!(w.get(old), Block::Iron);
            assert_ne!(w.get(old - IVec3::Y), Block::Copper);
        }
    }
}

#[test]
fn mining_is_a_real_time_cost_and_the_gear_lasts_one_life() {
    for arena in Arena::CLASSIC {
        let mut g = Game::practice_on(arena);
        let [a, _, b, ..] = arena.iron_nodes(Team::Tide);
        assert_eq!(g.state.players[0].pack, Pack::default());
        craft(&mut g, Recipe::Plate);
        assert!(!g.state.players[0].pack.plate);
        mine(&mut g, a, 53);
        assert_eq!(g.terrain.get(a), Block::Iron);
        assert_eq!(g.state.players[0].pack.iron, 0);
        mine(&mut g, a, 1);
        assert_eq!(g.terrain.get(a), Block::Air);
        assert_eq!(g.state.players[0].pack.iron, 3);
        craft(&mut g, Recipe::Plate);
        assert_eq!(g.state.players[0].pack.iron, 3);
        // The second ingot block is now visible one row farther down the pile.
        mine(&mut g, b, 54);
        craft(&mut g, Recipe::Plate);
        assert!(g.state.players[0].pack.plate);
        assert_eq!(g.state.players[0].pack.iron, 0);
        let p = &mut g.state.players[0];
        p.pos = vec3(0.5, 28., 0.5);
        p.vel = vec3(0., -40., 0.);
        for _ in 0..20 {
            g.step();
        }
        assert!(!g.state.players[0].alive(), "plate cannot save an unbroken fall");
        for _ in 0..SPAWN_DELAY {
            g.step();
        }
        assert_eq!(g.state.players[0].pack, Pack::default());
        assert_eq!(g.state.players[0].hp, HP);
    }
}

#[test]
fn depleted_iron_waits_for_players_and_builds_before_regrowing() {
    let mut g = Game::practice();
    let at = iron_nodes(Team::Tide)[0];
    mine(&mut g, at, 54);
    tick(&mut g, Item::Blade, 0, Vec3::X, None);
    g.state.players[0].pos = center(at) - Vec3::Y * 0.5;
    for _ in 0..HZ * 31 {
        g.step();
    }
    assert_eq!(g.terrain.get(at), Block::Air);
    g.state.players[0].pos = world::spawn(0);
    g.terrain.set(at, Block::Tide);
    for _ in 0..HZ * 2 {
        g.step();
    }
    assert_eq!(g.terrain.get(at), Block::Tide);
    g.terrain.set(at, Block::Air);
    for _ in 0..HZ {
        g.step();
    }
    assert_eq!(g.terrain.get(at), Block::Iron);
    assert!(g.welcome(0).edits.is_empty(), "{:?}", g.welcome(0).edits);
}

#[test]
fn craft_is_paid_exactly_once_even_across_coalescing_and_replays() {
    let mut g = Game::practice();
    let first = Input { seq: 1, craft: Some(Recipe::Ladders), ..Input::default() };
    let next = Input { seq: 2, ..Input::default() };
    assert!(g.input(0, first));
    assert!(g.input(0, next));
    g.step();
    assert_eq!(g.state.players[0].pack.ladders, 8);
    assert_eq!(g.state.players[0].bricks, 60);
    assert!(!g.input(0, first));
    assert!(g.input(0, Input { craft: Some(Recipe::Ladders), ..next }));
    for _ in 0..6 {
        g.step();
    }
    assert_eq!(g.state.players[0].pack.ladders, 8);
    let events = g.take_events();
    assert_eq!(events.iter().filter(|e| e.kind == Effect::Craft(Recipe::Ladders)).count(), 1);
    for _ in 0..5 {
        craft(&mut g, Recipe::Ladders);
    }
    assert_eq!(g.state.players[0].pack.ladders, 32);
    assert_eq!(g.state.players[0].bricks, 48);
    g.state.players[0].bricks = 1;
    craft(&mut g, Recipe::Buttons);
    assert_eq!(g.state.players[0].pack.buttons, 0);
    assert_eq!(g.state.players[0].bricks, 1);
}

#[test]
fn upgraded_tools_change_mining_and_melee_and_armor_reduces_the_hit() {
    let fight = |recipe: Option<Recipe>, plate: bool| {
        let mut g = Game::new();
        g.state.players.truncate(2);
        g.join();
        g.join();
        g.state.players[0].pos = vec3(0.5, 9., 0.5);
        g.state.players[1].pos = vec3(2.5, 9., 0.5);
        g.state.players[1].immunity = 0;
        g.state.players[1].pack.plate = plate;
        g.state.players[0].pack.iron = 6;
        if let Some(recipe) = recipe {
            craft(&mut g, recipe);
            craft(&mut g, recipe);
            assert_eq!(g.state.players[0].pack.iron, 3);
        }
        let item = recipe.and_then(Recipe::item).unwrap_or_default();
        tick(&mut g, item, key::ACTION, Vec3::X, None);
        HP - g.state.players[1].hp
    };
    assert_eq!(fight(None, false), 25);
    assert_eq!(fight(Some(Recipe::Blade), false), 34);
    assert_eq!(fight(Some(Recipe::Blade), true), 24);
    assert_eq!(fight(Some(Recipe::Axe), false), 44);

    let mut g = Game::practice();
    let at = iron_nodes(Team::Tide)[0];
    g.state.players[0].pack.iron = 3;
    craft(&mut g, Recipe::Axe);
    mine(&mut g, at, 35);
    assert_eq!(g.terrain.get(at), Block::Iron);
    mine(&mut g, at, 1);
    assert_eq!(g.terrain.get(at), Block::Air);
}

#[test]
fn summit_temples_allow_fast_bridging_in_all_four_directions() {
    for team in Team::ALL {
        let origin = ivec3(91 * team.sign(), 8, 0);
        let mut g = Game::practice_on(Arena::Summit);
        for facing in Facing::ALL {
            let dir = facing.dir();
            for distance in 0..=24 {
                let floor = origin + dir * distance;
                assert!(g.terrain.get(floor).solid());
                for h in 1..=24 {
                    assert_eq!(g.terrain.get(floor + IVec3::Y * h), Block::Air);
                }
            }
            let edge = origin + dir * 24;
            let p = &mut g.state.players[0];
            p.pos = center(edge) + Vec3::Y * 0.5;
            p.vel = Vec3::ZERO;
            p.grounded = true;
            hold(&mut g, Item::Brick, key::FORWARD | key::ACTION, dir.as_vec3(), 22);
            for i in 1..=3 {
                assert_eq!(g.terrain.get(edge + dir * i), Block::Tide, "{team:?} {facing:?}");
            }
            assert!(g.state.players[0].grounded);
        }
    }
}

#[test]
fn stair_bridges_rise_in_every_direction_then_extend_into_a_sky_lane() {
    for d in Facing::ALL {
        let mut g = Game::practice();
        let base = ivec3(0, 17, 0);
        g.terrain.set(base, Block::Tide);
        g.state.players[0].pos = center(base) + Vec3::Y * 0.5;
        let forward = d.dir().as_vec3();
        // Slight mouse drift should not carry us sideways off a one-wide run.
        let aim = forward - Vec3::Y + forward.cross(Vec3::Y) * 0.18;
        let build = key::FORWARD | key::SNEAK | key::ACTION;
        // An empty slot cannot fabricate stairs.
        hold(&mut g, Item::Stair, key::SNEAK | key::ACTION, aim, 1);
        assert_eq!(g.terrain.get(base + d.dir() + IVec3::Y), Block::Air);
        craft(&mut g, Recipe::Stairs);
        hold(&mut g, Item::Stair, build, aim, 112);
        let p = &g.state.players[0];
        assert_eq!(p.pack.stairs, 0, "{d:?} {p:?}");
        assert_eq!(p.pos.y, 26., "{d:?} {p:?}");
        assert!(p.grounded);
        for i in 1..=8 {
            assert_eq!(g.terrain.get(base + (d.dir() + IVec3::Y) * i), Block::Stair(d));
        }
        hold(&mut g, Item::Brick, build, aim, 50);
        assert!(g.state.players[0].pos.y == 26. && g.state.players[0].grounded);
        for i in 9..=12 {
            assert_eq!(g.terrain.get(base + d.dir() * i + IVec3::Y * 8), Block::Tide);
        }
    }
}

#[test]
fn stair_treads_stop_arrows_at_the_real_height_and_need_headroom() {
    let mut g = Game::practice();
    let at = ivec3(1, 9, 0);
    g.terrain.set(at, Block::Stair(Facing::East));
    let cast = |x| g.terrain.trace(vec3(x, 11., 0.5), Vec3::NEG_Y, 4., false).unwrap();
    assert_eq!(cast(1.25).distance, 1.5);
    assert_eq!(cast(1.75).distance, 1.);
    assert!(g.terrain.visible(vec3(1.1, 9.75, -1.), vec3(1.1, 9.75, 2.)));
    assert!(!g.terrain.visible(vec3(1.7, 9.75, -1.), vec3(1.7, 9.75, 2.)));
    g.terrain.set(at + IVec3::Y * 2, Block::Stone);
    g.state.players[0].pos = vec3(0.5, 9., 0.5);
    hold(&mut g, Item::Blade, key::FORWARD, Vec3::X, 10);
    assert!(g.state.players[0].pos.x < 0.7);
    assert_eq!(g.state.players[0].pos.y, 9.);
}

#[test]
fn ladders_attach_extend_climb_hold_and_fall_with_the_backing_wall() {
    let mut g = Game::practice();
    g.state.players[0].pos = vec3(0.5, 9., 0.5);
    for y in 9..=14 {
        g.terrain.set(ivec3(3, y, 0), Block::Stone);
    }
    craft(&mut g, Recipe::Ladders);
    hold(&mut g, Item::Ladder, key::ACTION, Vec3::NEG_Y, 1);
    assert_eq!(g.state.players[0].pack.ladders, 8, "floor is not a wall");
    hold(&mut g, Item::Ladder, key::ACTION, vec3(2.5, -1.08, 0.), 26);
    for y in 9..=14 {
        assert_eq!(g.terrain.get(ivec3(2, y, 0)), Block::Ladder(Facing::East), "y={y}");
    }
    assert_eq!(g.state.players[0].pack.ladders, 2);
    hold(&mut g, Item::Ladder, key::FORWARD, Vec3::X, 22);
    let y = g.state.players[0].pos.y;
    assert!(y > 10.);
    hold(&mut g, Item::Blade, key::SNEAK, Vec3::X, 12);
    assert_eq!(g.state.players[0].pos.y, y);
    hold(&mut g, Item::Blade, key::FORWARD, Vec3::X, 39);
    assert!(g.state.players[0].pos.x > 3. && g.state.players[0].pos.y >= 15., "{:?}", g.state.players[0]);
    g.state.players[0].pos = vec3(3.5, 15., 0.5);
    g.state.players[0].vel = Vec3::ZERO;
    mine(&mut g, ivec3(3, 14, 0), 19);
    assert_eq!(g.terrain.get(ivec3(2, 14, 0)), Block::Air);
}

#[test]
fn trench_buttons_keep_both_sides_out_of_the_build_cell_until_cleared() {
    for arena in Arena::CLASSIC {
        for team in Team::ALL {
            let mut g = Game::practice_on(arena);
            let at = arena.objective(team) + ivec3(0, -2, 3);
            let rock = at - IVec3::Y;
            assert_eq!(g.terrain.get(rock), Block::Bedrock);
            g.state.players[0].pos = center(at) + vec3(0., 0.5, 1.);
            let floor = center(at) + Vec3::Y * 0.5 - g.state.players[0].eye();
            craft(&mut g, Recipe::Buttons);
            hold(&mut g, Item::Button, key::ACTION, floor, 1);
            assert_eq!(g.state.players[0].pack.buttons, 8);
            mine(&mut g, at, 19);
            assert_eq!(g.terrain.get(at), Block::Air);
            let aim = center(rock) + Vec3::Y * 0.5 - g.state.players[0].eye();
            hold(&mut g, Item::Button, key::ACTION, aim, 1);
            assert_eq!(g.terrain.get(at), Block::Button);
            assert!(!g.terrain.get(at).solid());
            assert_eq!(g.state.players[0].pack.buttons, 7);
            let mut builder = g.state.players[0].clone();
            builder.pack.stairs = 8;
            for item in [Item::Brick, Item::Stair] {
                builder.item = item;
                for id in 0..=1 {
                    builder.id = id;
                    assert!(!g.can_place(&builder, at));
                    assert!(!g.can_place(&builder, at + IVec3::Y));
                }
            }
            hold(&mut g, Item::Brick, key::ACTION, aim, 6);
            assert_eq!(g.terrain.get(at), Block::Button);
            hold(&mut g, Item::Axe, key::ACTION, aim, 15);
            assert_eq!(g.terrain.get(at), Block::Air);
            assert_eq!(g.state.players[0].pack.buttons, 8);
            hold(&mut g, Item::Brick, key::ACTION, aim, 1);
            assert_eq!(g.terrain.get(at), Block::Tide);
            assert_eq!(g.terrain.get(rock), Block::Bedrock);
        }
    }
}

#[test]
fn a_water_landing_preserves_one_short_critical_strike() {
    fn dive(wait: u16) -> (i16, Option<u8>) {
        let mut g = Game::practice_with_players(Arena::Sunvault, 2);
        g.state.players[0].pos = vec3(0.5, 10.1, 0.5);
        g.state.players[0].vel = -Vec3::Y * 38.;
        g.state.players[1].pos = vec3(2.5, 9., 0.5);
        g.state.players[1].immunity = 0;
        tick(&mut g, Item::Bucket, key::ACTION, Vec3::NEG_Y, None);
        assert!(g.state.players[0].wet);
        assert_eq!(g.state.players[0].dive, DIVE_TICKS);
        for _ in 0..wait {
            g.step();
        }
        let aim = g.state.players[1].pos + Vec3::Y - g.state.players[0].eye();
        tick(&mut g, Item::Blade, key::ACTION, aim, None);
        assert_eq!(g.state.players[0].dive, 0);
        let hit = g.take_events().into_iter().find_map(|e| match e.kind {
            Effect::DiveHit(damage) if e.actor == 0 && e.target == Some(1) => Some(damage),
            _ => None,
        });
        (HP - g.state.players[1].hp, hit)
    }
    assert_eq!(dive(2), (37, Some(37)));
    assert_eq!(dive(DIVE_TICKS), (25, None));
}

#[test]
fn a_miss_spends_the_dive_without_reporting_a_hit() {
    let mut g = Game::practice_with_players(Arena::Sunvault, 2);
    g.state.players[0].pos = vec3(0.5, 9., 0.5);
    g.state.players[0].dive = DIVE_TICKS;
    g.state.players[1].pos = vec3(2.5, 9., 0.5);
    g.state.players[1].immunity = 0;
    let dir = Vec3::NEG_X;
    tick(&mut g, Item::Blade, key::ACTION, dir, None);
    assert_eq!(g.state.players[0].dive, 0);
    assert_eq!(g.state.players[1].hp, HP);
    assert!(!g.take_events().iter().any(|e| matches!(e.kind, Effect::DiveHit(_))));
    hold(&mut g, Item::Blade, key::ACTION, Vec3::X, 15);
    assert_eq!(g.state.players[1].hp, HP - 25);
    assert!(!g.take_events().iter().any(|e| matches!(e.kind, Effect::DiveHit(_))));
}

#[test]
fn bots_mix_openings_then_race_for_height_and_water_landings() {
    for arena in Arena::CLASSIC {
        let mut g = Game::on_map(arena);
        let mut climbed = [false; 2];
        let mut bridges = [false; 2];
        let mut extra_height = false;
        let mut buttons = [0; 2];
        let (mut steps, mut rungs, mut clutches) = (0, 0, 0);
        for t in 1..=HZ * 29 {
            g.step();
            if t == HZ {
                for p in &g.state.players[..2] {
                    assert!(p.pos.x.abs() < 33. && p.pack == Pack::default());
                }
                assert!(g.state.players[2..4].iter().all(|p| p.mining.is_some()));
            }
            if t == HZ * 4 {
                assert!(g.state.players[2..4].iter().all(|p| p.pack.axe || p.pack.blade));
                assert!(g.state.players[6..8].iter().all(|p| p.pack.plate));
            }
            for p in &g.state.players[4..6] {
                climbed[p.team() as usize] |= p.pos.y >= 17.;
                extra_height |= p.pos.y >= 19.9;
            }
            for world::Edit(at, block, _) in g.terrain.take_edits() {
                match block {
                    Block::Button => buttons[(at.x > 0) as usize] += 1,
                    Block::Stair(_) => steps += 1,
                    Block::Ladder(_) => rungs += 1,
                    Block::Tide | Block::Flare if at.y >= 16 && at.x.abs() < 11 => {
                        bridges[block.team().unwrap() as usize] = true;
                    }
                    _ => {}
                }
            }
            for event in g.take_events() {
                if event.kind == Effect::Save && event.actor / 2 == 2 {
                    clutches += 1;
                }
            }
        }
        assert!(buttons.iter().all(|&b| b >= 1), "{arena:?} {buttons:?}");
        if arena == Arena::Breakwater {
            // Ship crews board across the water instead of using Sunvault's sky pier.
            assert!(g.terrain.patch().iter().any(|e| e.0.x.abs() < 4 && e.1.team().is_some()));
            continue;
        }
        assert!(steps > 8 && rungs >= 8 && extra_height, "{arena:?} {steps} {rungs}");
        assert_eq!(climbed, [true; 2]);
        assert_eq!(bridges, [true; 2]);
        assert!(clutches > 0, "{arena:?}");
    }
}

#[test]
fn a_raider_has_to_disarm_a_button_before_building_cover() {
    let raid = |button: bool| {
        let mut game = Game::new();
        game.state.players.truncate(3);
        game.join();
        game.join();
        game.state.players[2].pos = vec3(28.5, 9., -0.5);
        let socket = ivec3(29, 8, -1);
        game.terrain.set(socket, if button { Block::Button } else { Block::Air });
        for tick in 1..=32 {
            game.step();
            if game.terrain.get(socket) == Block::Tide {
                assert_eq!(game.state.players[2].pack.buttons, u8::from(button));
                return tick;
            }
        }
        panic!("raider didn't build the post");
    };
    assert!(raid(true) >= raid(false) + Block::Button.mining_ticks() as i32);
}

#[test]
fn buttons_are_passable_and_explosives_clear_them_without_lifting_bedrock() {
    let mut g = Game::practice();
    let at = ivec3(-31, 8, 3);
    g.terrain.set(at, Block::Button);
    g.state.players[0].pos = center(at) + Vec3::Y * 0.6;
    hold(&mut g, Item::Blade, 0, Vec3::NEG_Y, 12);
    assert_eq!(g.state.players[0].pos.y, 8.);
    assert!(g.state.players[0].grounded);
    let mut other = g.state.players[0].clone();
    for item in [Item::Tnt, Item::Bucket, Item::Ladder] {
        other.item = item;
        assert!(!g.can_place(&other, at));
    }
    g.state.players[0].pos = center(at) + vec3(0., 0.5, 1.);
    let target = center(at) + Vec3::X + Vec3::Y * 0.5 - g.state.players[0].eye();
    tick(&mut g, Item::Tnt, key::ACTION, target, None);
    assert_eq!(g.state.shots.len(), 1);
    for _ in 0..76 {
        g.step();
    }
    assert_eq!(g.terrain.get(at), Block::Air);
    assert_eq!(g.terrain.get(at - IVec3::Y), Block::Bedrock);
}
