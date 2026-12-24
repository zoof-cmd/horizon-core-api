use horizon_core_api::attachments::{self, AttachmentCodec, AttachmentError, AttachmentType, Audience, Holder};
use mod_api::{Compound, ServerHost, Tag, Text};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Mutex;

static PENDING: AtomicI32 = AtomicI32::new(0);
static PROBES: Mutex<Vec<(String, u128, bool, i64)>> = Mutex::new(Vec::new());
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

// A distinct, persistent value per player. `get_existing` lets the test tell
// a restored value from a default inserted during the new login.
static IDENTITY: AttachmentType<i64> = attachments::saved(
    "hca_consumer", "identity_probe", || 0,
    AttachmentCodec {
        encode: |n| Ok([("value".into(), Tag::Long(*n))].into()),
        decode: |data: &Compound| match data.get(&"value".into()) {
            Some(Tag::Long(n)) => Ok(*n),
            _ => Err(AttachmentError::Decode),
        },
    },
    true,
    Audience::ServerOnly,
);

pub fn join(host: &mut dyn ServerHost, player: u128, name: &str) -> Result<(), AttachmentError> {
    let holder = Holder::Player(player);
    let count = LOGINS.get(host, holder)?.saturating_add(1);
    LOGINS.set(host, holder, count)?;
    PENDING.store(count, Ordering::Release);

    let existing = IDENTITY.get_existing(host, holder)?;
    let value = match existing {
        Some(value) => value,
        None => {
            let value = ((player as u64) ^ ((player >> 64) as u64)) as i64;
            IDENTITY.set(host, holder, value)?;
            value
        }
    };
    PROBES.lock().unwrap().push((name.to_owned(), player, existing.is_some(), value));
    Ok(())
}

pub fn report(host: &mut dyn ServerHost) {
    let count = PENDING.swap(0, Ordering::AcqRel);
    if count != 0 {
        let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: saved logins={count}")));
    }
    let probes = std::mem::take(&mut *PROBES.lock().unwrap());
    for (name, uuid, present, value) in probes {
        let _ = host.messages().broadcast(Text::literal(format!(
            "hca_attach: name={name} uuid={uuid} present={} value={value}", u8::from(present)
        )));
    }
}
