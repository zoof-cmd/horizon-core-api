use horizon_core_api::attachments::{self, AttachmentCodec, AttachmentError, AttachmentType, Audience, Holder};
use mod_api::{Compound, ServerHost, Tag, Text};
use std::sync::atomic::{AtomicI32, Ordering};

static PENDING: AtomicI32 = AtomicI32::new(0);
static LOGINS: AttachmentType<i32> = attachments::saved(
    "hca_consumer", "logins", || 0,
    AttachmentCodec {
        encode: |n| Ok([("count".into(), Tag::Int(*n))].into()),
        decode: |data: &Compound| match data.get(&"count".into()) {
            Some(Tag::Int(n)) => Ok(*n),
            _ => Err(AttachmentError::Decode),
        },
    },
    true,
    Audience::ServerOnly,
);

pub fn join(host: &mut dyn ServerHost, player: u128) -> Result<(), AttachmentError> {
    let holder = Holder::Player(player);
    let count = LOGINS.get(host, holder)?.saturating_add(1);
    LOGINS.set(host, holder, count)?;
    PENDING.store(count, Ordering::Release);
    Ok(())
}

pub fn report(host: &mut dyn ServerHost) {
    let count = PENDING.swap(0, Ordering::AcqRel);
    if count != 0 {
        let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: saved logins={count}")));
    }
}
