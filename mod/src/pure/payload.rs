//! Identifiers for application-defined packet payloads.
use std::marker::PhantomData;

/// A payload declares its typed channel; transport registration remains explicit.
pub trait CustomPacketPayload: Sized {
    fn payload_type() -> PayloadType<Self>;
}

/// Java `CustomPacketPayload.Type`: the type parameter prevents mixing payloads.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct PayloadType<T> {
    id: &'static str,
    marker: PhantomData<fn() -> T>,
}
impl<T> PayloadType<T> {
    pub const fn new(id: &'static str) -> Self { Self { id, marker: PhantomData } }
    pub const fn id(&self) -> &'static str { self.id }
}
impl<T> Copy for PayloadType<T> {}
impl<T> Clone for PayloadType<T> { fn clone(&self) -> Self { *self } }
