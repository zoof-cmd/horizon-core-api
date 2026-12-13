use horizon_core_api_pure::bytebuf::{Error, FriendlyByteBuf};
use horizon_core_api_pure::stream_codec::{ByteBufCodecs as C, Composite, encode_list, decode_list, encode_optional, decode_optional};
use horizon_core_api_pure::payload::{CustomPacketPayload, PayloadType};

struct Ping;
impl CustomPacketPayload for Ping {
    fn payload_type() -> PayloadType<Self> { PayloadType::new("demo:ping") }
}
#[test]
fn payload_type_preserves_channel() {
    assert_eq!(Ping::payload_type().id(), "demo:ping");
}
#[test]
fn six_field_composite_roundtrips_in_order() {
    let codec = (C::VAR_INT, C::BOOL, C::INT, C::LONG, C::FLOAT, C::STRING_UTF8);
    let value = (-1, true, 42, -123_i64, 1.5_f32, "hello".to_owned());
    let mut b = FriendlyByteBuf::new();
    codec.encode_fields(&mut b, &value).unwrap();
    assert_eq!(codec.decode_fields(&mut b).unwrap(), value);
    assert_eq!(b.remaining(), 0);
}

#[test]
fn vanilla_varint_vectors_and_boundaries() {
    for (value, bytes) in [(0,vec![0]),(127,vec![127]),(128,vec![128,1]),(255,vec![255,1]),(-1,vec![255,255,255,255,15]),(i32::MIN,vec![128,128,128,128,8]),(i32::MAX,vec![255,255,255,255,7])] {
        let mut b=FriendlyByteBuf::new(); b.write_var_int(value); assert_eq!(b.clone().into_bytes(),bytes);
        assert_eq!(b.read_var_int(),Ok(value));
    }
    assert_eq!(FriendlyByteBuf::from_bytes(vec![128;6]).read_var_int(),Err(Error::VarIntTooLong));
    assert_eq!(FriendlyByteBuf::from_bytes(vec![128]).read_var_int(),Err(Error::EndOfInput));
}

#[test]
fn bounded_lists_optionals_and_big_endian_primitives() {
    let mut b = FriendlyByteBuf::new();
    encode_list(C::VAR_INT, &mut b, &[1, -1, 128], 3).unwrap();
    encode_optional(C::INT, &mut b, &Some(-25)).unwrap();
    encode_optional(C::INT, &mut b, &None).unwrap();
    assert_eq!(decode_list(C::VAR_INT, &mut b, 3).unwrap(), vec![1,-1,128]);
    assert_eq!(decode_optional(C::INT, &mut b).unwrap(), Some(-25));
    assert_eq!(decode_optional(C::INT, &mut b).unwrap(), None);
    assert_eq!(decode_list(C::VAR_INT, &mut FriendlyByteBuf::from_bytes(vec![255,255,255,255,15]), 10), Err(Error::Length));
    assert_eq!(encode_list(C::INT, &mut FriendlyByteBuf::new(), &[1,2], 1), Err(Error::Length));
}
#[test]
fn utf_limits_and_packed_signed_position() {
    let mut b=FriendlyByteBuf::new();
    assert_eq!(b.write_utf("😀",1),Err(Error::Length));
    b.write_utf("é😀",3).unwrap(); b.write_block_pos([-30_000_000,-64,30_000_000]);
    assert_eq!(b.read_utf(3).unwrap(),"é😀");
    assert_eq!(b.read_block_pos().unwrap(),[-30_000_000,-64,30_000_000]);
}
