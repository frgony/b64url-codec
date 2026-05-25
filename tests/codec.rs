use b64url::{decode, decode_any, encode, DecodeError};

#[test]
fn round_trips_all_bytes_standard() {
    let data: Vec<u8> = (0..=255).collect();
    let text = encode(&data, false);
    assert_eq!(decode(&text, false).unwrap(), data);
}

#[test]
fn round_trips_all_bytes_url_safe() {
    let data: Vec<u8> = (0..=255).rev().collect();
    let text = encode(&data, true);
    assert_eq!(decode(&text, true).unwrap(), data);
}

#[test]
fn known_vectors_match_rfc4648() {
    assert_eq!(encode(b"", false), "");
    assert_eq!(encode(b"f", false), "Zg==");
    assert_eq!(encode(b"fo", false), "Zm8=");
    assert_eq!(encode(b"foo", false), "Zm9v");
    assert_eq!(encode(b"foob", false), "Zm9vYg==");
    assert_eq!(encode(b"fooba", false), "Zm9vYmE=");
    assert_eq!(encode(b"foobar", false), "Zm9vYmFy");
}

#[test]
fn url_safe_uses_dash_and_underscore() {
    let data = [0xfb, 0xff];
    assert_eq!(encode(&data, false), "+/8=");
    assert_eq!(encode(&data, true), "-_8");
    assert_eq!(decode("-_8", true).unwrap(), data);
    assert_eq!(decode_any("+/8=").unwrap(), data);
}

#[test]
fn bad_characters_are_reported() {
    match decode("abc$", false) {
        Err(DecodeError::InvalidCharacter { ch, index }) => {
            assert_eq!(ch, '$');
            assert_eq!(index, 3);
        }
        other => panic!("unexpected result: {other:?}"),
    }
}

#[test]
fn alphabets_stay_strict() {
    assert!(decode("-_8", false).is_err());
    assert!(decode("+/8=", true).is_err());
}
