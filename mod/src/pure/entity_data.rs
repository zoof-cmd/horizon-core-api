//! Per-type field allocation. 255 terminates a Java entity metadata list.
use std::any::TypeId;

#[derive(Debug, PartialEq, Eq)]
pub enum SchemaError { Exhausted, WrongType, Duplicate, Missing }

#[derive(Default)]
pub struct Schema(Vec<(TypeId, bool)>);
impl Schema {
    pub fn allocate<T: 'static>(&mut self) -> Result<u8, SchemaError> {
        if self.0.len() >= 255 { return Err(SchemaError::Exhausted); }
        let id = self.0.len() as u8;
        self.0.push((TypeId::of::<T>(), false));
        Ok(id)
    }
    pub fn define<T: 'static>(&mut self, id: u8) -> Result<(), SchemaError> {
        let (ty, defined) = self.0.get_mut(id as usize).ok_or(SchemaError::Missing)?;
        if *ty != TypeId::of::<T>() { return Err(SchemaError::WrongType); }
        if *defined { return Err(SchemaError::Duplicate); }
        *defined = true;
        Ok(())
    }
    pub fn finish(&self) -> Result<(), SchemaError> {
        if self.0.iter().all(|(_, defined)| *defined) { Ok(()) } else { Err(SchemaError::Missing) }
    }
}
