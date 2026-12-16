//! Horizon world adapter for `raid_location`.
use std::cell::RefCell;
use minecolonies_colony::raids::SpawnBuildingKind;
use minecolonies_data::rand::Rand;
use mod_api::{Compound, HostBlockStates, LevelRef, RandomSource, ServerHost, Tag};

use crate::raid_location::{Building, SpawnWorld};

fn buildings(colony: &Compound) -> Option<Vec<Building>> {
    let Tag::Compound(manager) = colony.get(&"buildingManager".into())? else { return None };
    let Tag::List(entries) = manager.get(&"buildings".into())? else { return None };
    let registry = minecolonies_colony::buildings::BuildingRegistry::minecolonies();
    entries.iter().map(|entry| {
        let Tag::Compound(entry) = entry else { return None };
        let Tag::String(kind) = entry.get(&"type".into())? else { return None };
        let kind = kind.to_string_lossy();
        registry.get(&kind)?;
        let Tag::Compound(pos) = entry.get(&"location".into())? else { return None };
        let (Tag::Int(x), Tag::Int(y), Tag::Int(z)) =
            (pos.get(&"x".into())?, pos.get(&"y".into())?, pos.get(&"z".into())?) else { return None };
        let level = match entry.get(&"schematicLevel".into()).or_else(|| entry.get(&"buildingLevel".into()))
            .or_else(|| entry.get(&"level".into())) {
                None => 0, Some(Tag::Int(level)) => *level, _ => return None,
            };
        let building = minecolonies_colony::buildings::Building::new(&kind, [*x, *y, *z], "", "");
        let kind = if kind == "minecolonies:guardtower" { SpawnBuildingKind::GuardTower }
            else if minecolonies_colony::population::living_module(&registry, &building).is_some() { SpawnBuildingKind::Living }
            else if kind == "minecolonies:townhall" { SpawnBuildingKind::TownHall }
            else { SpawnBuildingKind::Other };
        Some(Building { pos: [*x, *y, *z], level, kind })
    }).collect()
}

struct World<'a> {
    host: RefCell<&'a mut dyn ServerHost>,
    level: LevelRef,
    colony: i32,
}

impl World<'_> {
    fn block(&self, pos: [i32; 3]) -> Option<(bool, bool, bool)> {
        let host = &mut **self.host.borrow_mut();
        if !self.level.is_loaded(host, pos) { return None; }
        let state = self.level.block_state(host, pos)?;
        let id = host.block_state_string(state)?;
        let air = matches!(id.split('[').next()?, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air");
        // isSolidRender is more restrictive than Java BlockState.isSolid.
        let solid = host.block_states().is_solid_render(state)?;
        let fluid = self.level.fluid_state(host, pos)?;
        let liquid = fluid.fluid.id(host) != "minecraft:empty";
        Some((air, solid, liquid))
    }

    fn select(&self, pos: [i32; 3], solid: bool) -> bool {
        let Some((air, ground, liquid)) = self.block(pos) else { return false };
        let above = [pos[0], pos[1].saturating_add(1), pos[2]];
        let Some((air1, _, _)) = self.block(above) else { return false };
        if !solid { return air && air1; }
        let above2 = [pos[0], pos[1].saturating_add(2), pos[2]];
        (ground || liquid) && air1 && self.block(above2).is_some_and(|v| v.0)
    }

    fn around(&self, start: [i32; 3], vertical: i32, horizontal: i32, solid: bool) -> Option<[i32; 3]> {
        if self.select(start, solid) { return Some(start); }
        for [x, z] in [[0, -1], [1, 0], [0, 1], [-1, 0]] {
            let pos = [start[0].wrapping_add(x), start[1], start[2].wrapping_add(z)];
            if self.select(pos, solid) { return Some(pos); }
        }
        let mut y: i32 = 0;
        let mut offset: i32 = 1;
        for _ in 0..vertical + 2 {
            for steps in 1..=horizontal {
                let mut pos = [start[0].wrapping_sub(steps), start[1].wrapping_add(y), start[2].wrapping_sub(steps)];
                for [dx, dz] in [[1, 0], [0, 1], [-1, 0], [0, -1]] {
                    for _ in 0..=steps {
                        pos[0] = pos[0].wrapping_add(dx);
                        pos[2] = pos[2].wrapping_add(dz);
                        if self.select(pos, solid) { return Some(pos); }
                    }
                }
            }
            y = y.wrapping_add(offset);
            offset = if offset > 0 { -offset - 1 } else { -offset + 1 };
        }
        None
    }
}

impl SpawnWorld for World<'_> {
    fn loaded(&self, pos: [i32; 3]) -> bool {
        self.level.is_loaded(&**self.host.borrow(), pos)
    }
    fn other_colony(&self, pos: [i32; 3]) -> bool {
        let host = &mut **self.host.borrow_mut();
        match crate::colony_manager::read_claim(host, [pos[0].div_euclid(16), pos[2].div_euclid(16)]) {
            Ok(Some(owner)) => owner != self.colony,
            Ok(None) => false,
            Err(_) => true,
        }
    }
    fn floor(&self, pos: [i32; 3]) -> [i32; 3] {
        // Conservative bounded search; Java's mutable BlockPos walk differs on
        // partially solid blocks, which the SDK cannot classify exactly.
        for offset in 0_i32..=50 {
            for y in [pos[1].saturating_sub(offset), pos[1].saturating_add(offset)] {
                let p = [pos[0], y, pos[2]];
                if self.select(p, true) { return p; }
            }
        }
        pos
    }
    fn solid_air_near(&self, pos: [i32; 3], vertical: i32, horizontal: i32) -> Option<[i32; 3]> {
        self.around(pos, vertical, horizontal, true)
    }
    fn double_air_near(&self, pos: [i32; 3], vertical: i32, horizontal: i32) -> Option<[i32; 3]> {
        self.around(pos, vertical, horizontal, false)
    }
    fn water(&self, pos: [i32; 3]) -> bool {
        let host = &mut **self.host.borrow_mut();
        self.level.fluid_state(host, pos).is_some_and(|fluid|
            host.fluid_in_tag(&fluid.fluid.id(host), "minecraft:water") == Some(true))
    }
}

struct Direction(u32);
impl Rand for Direction {
    fn next_int(&mut self, bound: u32) -> u32 { self.0 % bound }
}

pub(crate) fn choose(
    host: &mut dyn ServerHost, level: LevelRef, colony: &Compound, colony_id: i32, sky: bool,
) -> Option<[i32; 3]> {
    let buildings = buildings(colony)?;
    if !buildings.iter().any(|building| level.is_loaded(host, building.pos)) { return None; }
    let degree = level.with_random(host, |random| random.next_int_bound(360).ok()).flatten()? as u32;
    let mut random = Direction(degree);
    let world = World { host: RefCell::new(host), level, colony: colony_id };
    let pos = crate::raid_location::choose(&world, &buildings, &mut random, sky)?;
    let host = &mut **world.host.borrow_mut();
    let [min_x, min_z, max_x, max_z] = level.world_border(host)?;
    (f64::from(pos[0]) >= min_x && f64::from(pos[0]) < max_x &&
        f64::from(pos[2]) >= min_z && f64::from(pos[2]) < max_z).then_some(pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_buildings_and_rejects_incomplete_positions() {
        let entry: Compound = [
            ("type".into(), Tag::String("minecolonies:guardtower".into())),
            ("schematicLevel".into(), Tag::Int(2)),
            ("location".into(), Tag::Compound([
                ("x".into(), Tag::Int(-9)), ("y".into(), Tag::Int(70)), ("z".into(), Tag::Int(4)),
            ].into())),
        ].into();
        let colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![Tag::Compound(entry)])),
        ].into()))].into();
        let decoded = buildings(&colony).unwrap();
        assert_eq!(decoded[0].pos, [-9, 70, 4]);
        assert_eq!(decoded[0].level, 2);
        assert_eq!(decoded[0].kind, SpawnBuildingKind::GuardTower);
        assert!(buildings(&Compound::new()).is_none());
    }
}
