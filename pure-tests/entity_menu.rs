use horizon_core_api_pure::entity_menu::{decode, encode, HEADER_LEN, MAX_EXTRA_LEN};

#[test]
fn header_round_trip() {
    let bytes = encode(0x1234_5678, b"payload").unwrap();
    assert_eq!(&bytes[..6], b"HCAEM\x01");
    assert_eq!(decode(&bytes), Some((0x1234_5678, &b"payload"[..])));
}

#[test]
fn rejects_invalid_or_truncated_data() {
    let bytes = encode(42, b"hello").unwrap();
    for n in 0..bytes.len() {
        assert_eq!(decode(&bytes[..n]), None);
    }
    let mut invalid = bytes.clone();
    invalid[0] ^= 1;
    assert_eq!(decode(&invalid), None);
    invalid = bytes.clone();
    invalid[5] = 2;
    assert_eq!(decode(&invalid), None);
    invalid = bytes;
    invalid.push(0);
    assert_eq!(decode(&invalid), None);
}

#[test]
fn enforces_wire_limit_including_header() {
    let max = vec![0; MAX_EXTRA_LEN - HEADER_LEN];
    let bytes = encode(1, &max).unwrap();
    assert_eq!(bytes.len(), MAX_EXTRA_LEN);
    assert!(decode(&bytes).is_some());
    assert!(encode(1, &vec![0; max.len() + 1]).is_err());
    let mut oversized = bytes;
    oversized.push(0);
    assert_eq!(decode(&oversized), None);
}

#[test]
fn distance_limit_is_inclusive_and_rejects_non_finite_values() {
    use horizon_core_api_pure::entity_menu::within_distance;
    assert!(within_distance([0.0; 3], [3.0, 4.0, 0.0], 5.0));
    assert!(!within_distance([0.0; 3], [3.0, 4.0, 0.0], 4.9));
    assert!(!within_distance([0.0; 3], [0.0; 3], -1.0));
    assert!(!within_distance([f64::NAN, 0.0, 0.0], [0.0; 3], 8.0));
    assert!(!within_distance([0.0; 3], [0.0; 3], f64::INFINITY));
}
