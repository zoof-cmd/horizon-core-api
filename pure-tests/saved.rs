use horizon_core_api_pure::saved::Save;

struct Counter(i32);
impl Save<Vec<u8>, ()> for Counter {
    fn save(&self, tag: &mut Vec<u8>) -> Result<(), ()> {
        tag.extend(self.0.to_be_bytes());
        if self.0 < 0 { return Err(()); }
        Ok(())
    }
}

#[test]
fn fresh_tag_roundtrip_and_failed_write() {
    let bytes = Counter(65537).encode().unwrap();
    assert_eq!(i32::from_be_bytes(bytes.try_into().unwrap()), 65537);
    assert_eq!(Counter(-1).encode(), Err(()));
}
