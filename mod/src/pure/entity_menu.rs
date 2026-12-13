//! Versioned wire format for entity-bound menu opening data.
//!
//! Version 1 consists of `HCAEM`, one version byte, a big-endian `u32`
//! runtime entity ID, a big-endian `u32` payload length, and the payload.

/// Maximum size of the entire menu extra-data field.
pub const MAX_EXTRA_LEN: usize = 32 * 1024;
/// Size of the version 1 header.
pub const HEADER_LEN: usize = 5 + 1 + 4 + 4;

/// The extra data does not fit in the menu-opening packet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtraTooLarge;

/// Encode an entity ID and user data, rejecting data larger than the wire limit.
pub fn encode(entity_id: u32, extra: &[u8]) -> Result<Vec<u8>, ExtraTooLarge> {
    if extra.len() > MAX_EXTRA_LEN - HEADER_LEN {
        return Err(ExtraTooLarge);
    }
    let mut data = Vec::with_capacity(HEADER_LEN + extra.len());
    data.extend_from_slice(b"HCAEM\x01");
    data.extend_from_slice(&entity_id.to_be_bytes());
    data.extend_from_slice(&(extra.len() as u32).to_be_bytes());
    data.extend_from_slice(extra);
    Ok(data)
}

/// Decode a complete version 1 field, rejecting invalid or trailing bytes.
pub fn decode(data: &[u8]) -> Option<(u32, &[u8])> {
    if data.len() < HEADER_LEN || data.len() > MAX_EXTRA_LEN || &data[..6] != b"HCAEM\x01" {
        return None;
    }
    let id = u32::from_be_bytes(data[6..10].try_into().ok()?);
    let len = u32::from_be_bytes(data[10..14].try_into().ok()?) as usize;
    if len != data.len() - HEADER_LEN {
        return None;
    }
    Some((id, &data[HEADER_LEN..]))
}

/// Whether two positions are at most `max_distance` apart, rejecting non-finite input.
pub fn within_distance(a: [f64; 3], b: [f64; 3], max_distance: f64) -> bool {
    if !max_distance.is_finite() || max_distance < 0.0 {
        return false;
    }
    // hypot avoids overflowing the squared distance for large finite coordinates.
    let distance = (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2]);
    distance.is_finite() && distance <= max_distance
}
