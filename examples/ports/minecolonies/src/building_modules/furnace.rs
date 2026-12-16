//! Java FurnaceUserModule positions and legacy baker compatibility.
use mod_api::{Compound, Tag};
use super::{ModuleBinding, PersistentBuildingModule};

pub(super) struct FurnaceModule {
    binding: ModuleBinding,
    furnaces: Vec<[i32; 3]>,
}

impl FurnaceModule {
    pub(super) fn new(building: [i32; 3], key: &str) -> Self {
        Self {
            binding: ModuleBinding { building, producer_key: key.into(), dirty: false },
            furnaces: Vec::new(),
        }
    }

    /// The caller must check Java FurnaceBlock class compatibility.
    pub(super) fn register_furnace(&mut self, position: [i32; 3]) -> bool {
        if self.furnaces.contains(&position) { return false; }
        self.furnaces.push(position);
        true
    }

    pub(super) fn remove_furnace(&mut self, position: [i32; 3]) {
        if let Some(index) = self.furnaces.iter().position(|item| *item == position) {
            self.furnaces.remove(index);
        }
    }
}

fn position(value: &Tag) -> Result<[i32; 3], String> {
    let Tag::Compound(value) = value else { return Err("invalid furnace position".into()) };
    let mut pos = [0; 3];
    for (slot, key) in ["X", "Y", "Z"].iter().enumerate() {
        let Some(Tag::Int(value)) = value.get(&(*key).into()) else { return Err("invalid furnace coordinate".into()) };
        pos[slot] = *value;
    }
    Ok(pos)
}

impl PersistentBuildingModule for FurnaceModule {
    fn binding(&self) -> &ModuleBinding { &self.binding }

    fn on_registered_block(&mut self, block: &str, position: [i32; 3]) -> bool {
        // TODO(Library): identify third-party FurnaceBlock subclasses.
        block == "minecraft:furnace" && self.register_furnace(position)
    }

    fn read(&mut self, source: &Compound) -> Result<(), String> {
        let entries = match source.get(&"furnaces".into()) {
            None => return Ok(()),
            Some(Tag::List(entries)) => entries,
            _ => return Err("invalid furnaces".into()),
        };
        let mut positions = Vec::new();
        for entry in entries {
            let Tag::Compound(entry) = entry else { return Err("invalid furnace entry".into()) };
            for key in ["pos", "furnacePos"] {
                if let Some(value) = entry.get(&key.into()) { positions.push(position(value)?); }
            }
        }
        self.furnaces.extend(positions);
        Ok(())
    }

    fn write(&self, target: &mut Compound) -> Result<(), String> {
        let list = self.furnaces.iter().map(|pos| Tag::Compound([
            ("pos".into(), Tag::Compound([
                ("X".into(), Tag::Int(pos[0])),
                ("Y".into(), Tag::Int(pos[1])),
                ("Z".into(), Tag::Int(pos[2])),
            ].into())),
        ].into())).collect();
        target.insert("furnaces".into(), Tag::List(list));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building_modules::{read_module, write_module};

    fn pos(x: i32) -> Tag {
        Tag::Compound([("X".into(), Tag::Int(x)), ("Y".into(), Tag::Int(64)), ("Z".into(), Tag::Int(-1))].into())
    }

    #[test]
    fn java_legacy_baker_positions_and_duplicate_handling_roundtrip() {
        let mut building: Compound = [("furnaces".into(), Tag::List(vec![Tag::Compound([
            ("pos".into(), pos(1)), ("furnacePos".into(), pos(2)),
        ].into())]))].into();
        let mut module = FurnaceModule::new([1, 2, 3], "furnace");
        read_module(&mut module, &building).unwrap();
        assert_eq!(module.furnaces, vec![[1, 64, -1], [2, 64, -1]]);
        module.register_furnace([1, 64, -1]);
        module.register_furnace([3, 64, -1]);
        module.remove_furnace([2, 64, -1]);
        write_module(&module, &mut building).unwrap();
        let mut loaded = FurnaceModule::new([1, 2, 3], "furnace");
        read_module(&mut loaded, &building).unwrap();
        assert_eq!(loaded.furnaces, vec![[1, 64, -1], [3, 64, -1]]);
    }
}
