//! Java 1.20 network NBT used by the citizen view.
use mod_api::{Compound, PayloadWriter, Tag};

fn string(out: &mut PayloadWriter, value: &[u16]) -> Option<()> {
    let mut bytes = Vec::new();
    for &c in value {
        match c {
            1..=0x7f => bytes.push(c as u8),
            0..=0x7ff => {
                bytes.push((0xc0 | (c >> 6)) as u8);
                bytes.push((0x80 | (c & 0x3f)) as u8);
            }
            _ => {
                bytes.push((0xe0 | (c >> 12)) as u8);
                bytes.push((0x80 | ((c >> 6) & 0x3f)) as u8);
                bytes.push((0x80 | (c & 0x3f)) as u8);
            }
        }
    }
    out.u16(u16::try_from(bytes.len()).ok()?);
    out.raw(&bytes);
    Some(())
}

fn payload(out: &mut PayloadWriter, tag: &Tag, depth: usize) -> Option<()> {
    if depth > 64 { return None; }
    match tag {
        Tag::End => return None,
        Tag::Byte(v) => out.i8(*v),
        Tag::Short(v) => out.i16(*v),
        Tag::Int(v) => out.i32(*v),
        Tag::Long(v) => out.i64(*v),
        Tag::Float(v) => out.raw(&v.to_be_bytes()),
        Tag::Double(v) => out.raw(&v.to_be_bytes()),
        Tag::ByteArray(values) => { out.i32(i32::try_from(values.len()).ok()?); out.raw(values); }
        Tag::String(v) => string(out, &v.0)?,
        Tag::List(values) => {
            let kind = values.first().map_or(0, Tag::id);
            if values.iter().any(|v| v.id() != kind || v.id() == 0) { return None; }
            out.u8(kind);
            out.i32(i32::try_from(values.len()).ok()?);
            for value in values { payload(out, value, depth + 1)?; }
        }
        Tag::Compound(values) => {
            for (key, value) in values {
                if value.id() == 0 { return None; }
                out.u8(value.id());
                string(out, &key.0)?;
                payload(out, value, depth + 1)?;
            }
            out.u8(0);
        }
        Tag::IntArray(values) => {
            out.i32(i32::try_from(values.len()).ok()?);
            for value in values { out.i32(*value); }
        }
        Tag::LongArray(values) => {
            out.i32(i32::try_from(values.len()).ok()?);
            for value in values { out.i64(*value); }
        }
    }
    Some(())
}

pub(super) fn write(out: &mut PayloadWriter, compound: &Compound) -> Option<()> {
    out.u8(10);
    out.u16(0);
    payload(out, &Tag::Compound(compound.clone()), 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn writes_named_root_and_modified_utf8() {
        let nbt: Compound = [("x".into(), Tag::String("\0".into()))].into();
        let mut out = PayloadWriter::new(128);
        write(&mut out, &nbt).unwrap();
        assert_eq!(out.finish().unwrap(), vec![10,0,0, 8,0,1,b'x', 0,2,0xc0,0x80, 0]);
    }
}
