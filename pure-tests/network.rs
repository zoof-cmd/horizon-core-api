use horizon_core_api_pure::bytebuf::Error;
use horizon_core_api_pure::payload::Messages;

#[test]
fn legacy_channel_dispatch() {
    assert!(Messages::<()>::new("2", |s| s == "1", |_| true).is_err());
    let mut messages = Messages::new("2", |_| true, |s| s == "2").unwrap();
    messages.add(300, C::VAR_INT, "number").unwrap();
    assert!(messages.add(300, C::BOOL, "duplicate").is_err());
    assert!(messages.add(1, C::INT, "same type").is_err());
    messages.add(1, C::BOOL, "flag").unwrap();
    let bytes = messages.encode(&42i32).unwrap();
    assert_eq!(bytes, [172, 2, 42]);
    let (handler, body) = messages.route(bytes).unwrap();
    assert_eq!(*handler, "number");
    assert_eq!(C::VAR_INT.decode_frame(body), Ok(42));
    assert!(messages.route(vec![0]).is_err());
    assert!(messages.route(vec![128]).is_err());
    assert!(messages.route(vec![1; MAX_FRAME + 1]).is_err());
}
use horizon_core_api_pure::payload::{Direction, PayloadType};

#[test]
fn registration_validates_before_sealing() {
    let mut d = Direction::<u32, StreamCodec<i32>>::default();
    let ty = PayloadType::new("demo:x");
    let endpoint = d.register(ty, C::INT).unwrap();
    assert!(d.register(ty, C::VAR_INT).is_err());
    assert!(d.close().is_err());
    assert!(d
        .receive(PayloadType::<bool>::new("demo:x"), |_| C::INT)
        .is_err());
    d.receive(ty, |c| c).unwrap();
    assert!(d.receive(ty, |c| c).is_err());
    let (slot, codec) = d.close().unwrap().remove(ty.id()).unwrap();
    assert_eq!(codec.encode_frame(&1).unwrap(), [0, 0, 0, 1]);
    slot.set(7).unwrap();
    assert_eq!(endpoint.token(), Ok(&7));
    assert!(d.receive(ty, |c| c).is_err());
    assert!(d.register(ty, C::INT).is_err());
}
use horizon_core_api_pure::stream_codec::{ByteBufCodecs as C, StreamCodec, MAX_FRAME};

#[test]
fn custom_frames_are_exact_and_bounded() {
    let codec = StreamCodec::new(
        |b, v: &Vec<u8>| {
            b.write_bytes(v);
            Ok(())
        },
        |b| Ok(b.read_bytes(b.remaining())?.to_vec()),
    );
    let full = vec![42; MAX_FRAME];
    assert_eq!(
        codec.decode_frame(codec.encode_frame(&full).unwrap()),
        Ok(full)
    );
    let large = vec![0; MAX_FRAME + 1];
    assert_eq!(codec.encode_frame(&large), Err(Error::Length));
    assert_eq!(codec.decode_frame(large), Err(Error::Length));
    assert_eq!(
        C::VAR_INT.decode_frame(vec![1, 2]),
        Err(Error::TrailingBytes)
    );
    assert_eq!(C::VAR_INT.decode_frame(vec![128]), Err(Error::EndOfInput));
}
