//! Java 1.20.1 NBT value hash codes over the SDK's lossless NBT tree.
use mod_api::{Compound, Tag};

fn string_hash(units: &[u16]) -> i32 {
    units.iter().fold(0i32, |h, &u| h.wrapping_mul(31).wrapping_add(i32::from(u)))
}
fn sequence_hash(values: impl Iterator<Item = i32>) -> i32 {
    values.fold(1i32, |h, n| h.wrapping_mul(31).wrapping_add(n))
}
fn long_hash(bits: u64) -> i32 { (bits ^ (bits >> 32)) as i32 }

enum Work<'a> {
    Tag(&'a Tag),
    Compound(&'a Compound),
    ListFold,
    CompoundFold(i32),
    Finish,
}

fn hash(root: Work<'_>) -> i32 {
    let mut work = vec![root];
    let mut containers: Vec<i32> = Vec::new();
    let mut value = 0;
    while let Some(step) = work.pop() {
        match step {
            Work::Tag(Tag::List(items)) => {
                containers.push(1);
                work.push(Work::Finish);
                for item in items.iter().rev() {
                    work.push(Work::ListFold);
                    work.push(Work::Tag(item));
                }
            }
            Work::Tag(Tag::Compound(c)) => work.push(Work::Compound(c)),
            Work::Tag(Tag::End) => value = 0,
            Work::Tag(Tag::Byte(n)) => value = i32::from(*n),
            Work::Tag(Tag::Short(n)) => value = i32::from(*n),
            Work::Tag(Tag::Int(n)) => value = *n,
            Work::Tag(Tag::Long(n)) => value = long_hash(*n as u64),
            Work::Tag(Tag::Float(bits)) => value = if f32::from_bits(*bits).is_nan() { 0x7fc0_0000 } else { *bits as i32 },
            Work::Tag(Tag::Double(bits)) => value = long_hash(if f64::from_bits(*bits).is_nan() { 0x7ff8_0000_0000_0000 } else { *bits }),
            Work::Tag(Tag::String(s)) => value = string_hash(&s.0),
            Work::Tag(Tag::ByteArray(a)) => value = sequence_hash(a.iter().map(|&n| i32::from(n as i8))),
            Work::Tag(Tag::IntArray(a)) => value = sequence_hash(a.iter().copied()),
            Work::Tag(Tag::LongArray(a)) => value = sequence_hash(a.iter().map(|&n| long_hash(n as u64))),
            Work::Compound(c) => {
                containers.push(0);
                work.push(Work::Finish);
                for (key, item) in c.iter().rev() {
                    work.push(Work::CompoundFold(string_hash(&key.0)));
                    work.push(Work::Tag(item));
                }
            }
            Work::ListFold => if let Some(h) = containers.last_mut() { *h = h.wrapping_mul(31).wrapping_add(value); },
            Work::CompoundFold(key) => if let Some(h) = containers.last_mut() { *h = h.wrapping_add(key ^ value); },
            Work::Finish => if let Some(h) = containers.pop() { value = h; },
        }
    }
    value
}

/// Computes the Java 1.20.1 hash of an SDK NBT value, using wrapping arithmetic.
/// `End` hashes to zero as an extension for synthetic SDK trees, not Java parity.
/// Mixed lists are folded as provided; Java 1.20.1 loaded lists are homogeneous.
/// No serialization or negative-zero normalization is performed.
pub fn java_hash_code(tag: &Tag) -> i32 { hash(Work::Tag(tag)) }

/// Computes Java's order-independent `CompoundTag.hashCode` without cloning the tree.
pub fn compound_hash_code(c: &Compound) -> i32 { hash(Work::Compound(c)) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_types_and_compounds() {
        for (tag, expected) in [
            (Tag::End, 0), (Tag::Byte(-1), -1), (Tag::Short(-2), -2), (Tag::Int(17), 17),
            (Tag::Long(0x100000002), 3), (Tag::Float((-0.0f32).to_bits()), i32::MIN),
            (Tag::Float(0xff80_0001), 0x7fc0_0000), (Tag::Double(0xfff0_0000_0000_0001), 0x7ff8_0000),
            (Tag::Double((-0.0f64).to_bits()), i32::MIN), (Tag::String("😀".into()), 1772899),
            (Tag::ByteArray(vec![255, 2]), 932), (Tag::IntArray(vec![1, 2]), 994),
            (Tag::LongArray(vec![1, 2]), 994), (Tag::List(vec![Tag::Int(1), Tag::Int(2)]), 994),
            (Tag::List(vec![]), 1),
            (Tag::compound([("Damage", Tag::Int(3))]), 2039707532),
            (Tag::compound([("x", Tag::List(vec![Tag::Int(1), Tag::Int(2)]))]), 120 ^ 994),
        ] { assert_eq!(java_hash_code(&tag), expected, "{tag:?}"); }
        let mut unpaired = Tag::String("".into());
        if let Tag::String(s) = &mut unpaired { s.0.push(0xd800); }
        assert_eq!(java_hash_code(&unpaired), 0xd800);
        assert_eq!(java_hash_code(&Tag::String("Aa".into())), java_hash_code(&Tag::String("BB".into())));
        assert_eq!(compound_hash_code(&Compound::new()), 0);
    }

    #[test]
    fn deep_tree_and_order() {
        let mut tag = Tag::Int(7);
        for _ in 0..10000 { tag = Tag::List(vec![tag]); }
        let expected = (0..10000).fold(7i32, |h, _| 31i32.wrapping_add(h));
        assert_eq!(java_hash_code(&tag), expected);
        // SDK drop is recursive, unlike the hash walk.
        while let Tag::List(mut v) = tag { if let Some(child) = v.pop() { tag = child; } else { return; } }
        let a: Compound = [("a".into(), Tag::Byte(1)), ("z".into(), Tag::Int(9))].into();
        let b: Compound = a.iter().rev().map(|(k, v)| (k.clone(), v.clone())).collect();
        assert_eq!(compound_hash_code(&a), compound_hash_code(&b));
    }
}
