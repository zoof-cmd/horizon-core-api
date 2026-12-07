//! Typed data for individual players and entities. Sync sends to tracking clients too.
pub use mod_api::{AttachmentCodec, AttachmentType, AttachmentError, Holder};
#[derive(Clone, Copy)]
pub enum Audience { ServerOnly, TrackingClients }
/// Construct a persistent attachment. Use ServerOnly for private player data.
pub const fn saved<T>(namespace: &'static str, name: &'static str, default: fn() -> T, codec: AttachmentCodec<T>, copy_on_death: bool, audience: Audience) -> AttachmentType<T> {
    AttachmentType { namespace, name, default, codec: Some(codec), copy_on_death, sync: matches!(audience, Audience::TrackingClients) }
}
