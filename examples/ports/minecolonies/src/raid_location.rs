//! `RaidManager.calculateSpawnLocation` search over an explicitly supplied world.
use minecolonies_colony::raids::{self, SpawnBuildingKind};
use minecolonies_data::rand::Rand;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Building {
    pub pos: [i32; 3],
    pub level: i32,
    pub kind: SpawnBuildingKind,
}

pub(crate) trait SpawnWorld {
    fn loaded(&self, pos: [i32; 3]) -> bool;
    fn other_colony(&self, pos: [i32; 3]) -> bool;
    fn floor(&self, pos: [i32; 3]) -> [i32; 3];
    fn solid_air_near(&self, pos: [i32; 3], vertical: i32, horizontal: i32) -> Option<[i32; 3]>;
    fn double_air_near(&self, pos: [i32; 3], vertical: i32, horizontal: i32) -> Option<[i32; 3]>;
    fn water(&self, pos: [i32; 3]) -> bool;
}

/// Returns a candidate; `raiderEvent` still has to check the world border.
pub(crate) fn choose(
    world: &dyn SpawnWorld, buildings: &[Building], random: &mut dyn Rand, sky_raiders: bool,
) -> Option<[i32; 3]> {
    let loaded: Vec<_> = buildings.iter().filter(|b| world.loaded(b.pos)).map(|b| b.pos).collect();
    let (center, advance) = raids::spawn_target(&loaded, random)?;
    let closest = buildings.iter().filter(|b| b.level > 0 && world.loaded(b.pos))
        .min_by_key(|b| {
            b.pos.into_iter().zip(advance).map(|(a, b)| {
                let delta = i64::from(a) - i64::from(b);
                i128::from(delta) * i128::from(delta)
            }).sum::<i128>()
        })?;
    let start = [closest.pos[0], center[1], closest.pos[2]];
    let protection: Vec<_> = buildings.iter().map(|b| (b.pos, b.level, b.kind)).collect();
    let mut last = None;
    for _ in 0..8 {
        let Some(pos) = raids::find_spawn_point_in_directions(
            start, advance, &|pos| world.loaded(pos),
            &|pos| raids::is_valid_spawn_point(&protection, pos), &|pos| world.other_colony(pos),
        ) else { continue };
        last = Some(pos);
        if let Some(spawn) = world.solid_air_near(world.floor(pos), 30, 3) { return Some(spawn); }
        if world.water(pos) { return Some(pos); }
        if sky_raiders { break; }
    }
    let pos = last?;
    sky_raiders.then(|| world.double_air_near(world.floor(pos), 15, 10)).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_data::rand::JavaRandom;

    struct World { water: bool, sky: bool }
    impl SpawnWorld for World {
        fn loaded(&self, _: [i32; 3]) -> bool { true }
        fn other_colony(&self, _: [i32; 3]) -> bool { false }
        fn floor(&self, pos: [i32; 3]) -> [i32; 3] { pos }
        fn solid_air_near(&self, _: [i32; 3], _: i32, _: i32) -> Option<[i32; 3]> { None }
        fn double_air_near(&self, pos: [i32; 3], _: i32, _: i32) -> Option<[i32; 3]> { self.sky.then_some(pos) }
        fn water(&self, _: [i32; 3]) -> bool { self.water }
    }

    #[test]
    fn chooses_loaded_outside_point_or_water_fallback() {
        let mut random = JavaRandom::new(2);
        let buildings = [Building { pos: [0, 64, 0], level: 1, kind: SpawnBuildingKind::TownHall }];
        let pos = choose(&World { water: true, sky: false }, &buildings, &mut random, false).unwrap();
        assert!(raids::is_valid_spawn_point(&[([0, 64, 0], 1, SpawnBuildingKind::TownHall)], pos));
        assert!(choose(&World { water: false, sky: false }, &buildings, &mut random, false).is_none());
        assert!(choose(&World { water: false, sky: true }, &buildings, &mut random, true).is_some());
        assert!(choose(&World { water: true, sky: false }, &[], &mut random, false).is_none());
    }
}
