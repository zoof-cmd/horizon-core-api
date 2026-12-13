//! Serialize into a fresh tag, never publishing a partial write.
pub trait Save<Tag, E> {
    fn save(&self, tag: &mut Tag) -> Result<(), E>;

    fn encode(&self) -> Result<Tag, E> where Tag: Default {
        let mut tag = Tag::default();
        self.save(&mut tag)?;
        Ok(tag)
    }
}
