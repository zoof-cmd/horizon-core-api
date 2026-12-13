//! Typed data for individual players and entities. Sync sends to tracking clients too.
pub use mod_api::{AttachmentCodec, AttachmentType, AttachmentError, Holder};
#[derive(Clone, Copy)]
pub enum Audience { ServerOnly, TrackingClients }
/// Construct a persistent attachment. Use ServerOnly for private player data.
pub const fn saved<T>(namespace: &'static str, name: &'static str, default: fn() -> T, codec: AttachmentCodec<T>, copy_on_death: bool, audience: Audience) -> AttachmentType<T> {
    AttachmentType { namespace, name, default, codec: Some(codec), copy_on_death, sync: matches!(audience, Audience::TrackingClients) }
}

/// Fabric-shaped descriptor builder. Persistence and sync use the same SDK
/// codec; recipient predicates and a distinct network codec are not available.
pub struct AttachmentBuilder<T> {
    default: fn() -> T,
    codec: Option<AttachmentCodec<T>>,
    copy_on_death: bool,
    sync: bool,
}
impl<T> AttachmentBuilder<T> {
    pub fn persistent(mut self, codec: AttachmentCodec<T>) -> Self { self.codec = Some(codec); self }
    pub fn sync_to_tracking_clients(mut self) -> Self { self.sync = true; self }
    pub fn copy_on_death(mut self) -> Self { self.copy_on_death = true; self }
    pub fn initializer(mut self, default: fn() -> T) -> Self { self.default = default; self }
}
pub struct AttachmentRegistry;
impl AttachmentRegistry {
    /// The SDK requires static identifier parts and a default constructor.
    pub fn create<T>(namespace: &'static str, name: &'static str, initializer: fn() -> T, configure: impl FnOnce(AttachmentBuilder<T>) -> AttachmentBuilder<T>) -> AttachmentType<T> {
        let builder = configure(AttachmentBuilder { default: initializer, codec: None, copy_on_death: false, sync: false });
        AttachmentType { namespace, name, default: builder.default, codec: builder.codec, copy_on_death: builder.copy_on_death, sync: builder.sync }
    }
}
