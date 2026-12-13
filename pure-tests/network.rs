use horizon_core_api_pure::bytebuf::Error;
use horizon_core_api_pure::stream_codec::{ByteBufCodecs as C, StreamCodec, MAX_FRAME};

#[test]
fn custom_frames_are_exact_and_bounded() {
    let codec = StreamCodec::new(
        |b, v: &Vec<u8>| { b.write_bytes(v); Ok(()) },
        |b| Ok(b.read_bytes(b.remaining())?.to_vec()),
    );
    let full = vec![42; MAX_FRAME];
    assert_eq!(codec.decode_frame(codec.encode_frame(&full).unwrap()), Ok(full));
    let large = vec![0; MAX_FRAME + 1];
    assert_eq!(codec.encode_frame(&large), Err(Error::Length));
    assert_eq!(codec.decode_frame(large), Err(Error::Length));
    assert_eq!(C::VAR_INT.decode_frame(vec![1,2]), Err(Error::TrailingBytes));
    assert_eq!(C::VAR_INT.decode_frame(vec![128]), Err(Error::EndOfInput));
}
