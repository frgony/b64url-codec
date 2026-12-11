use b64url::{decode, DecodeError};

#[test]
fn missing_padding_is_fine() {
    assert_eq!(decode("TQ", false).unwrap(), b"M");
    assert_eq!(decode("TWE", false).unwrap(), b"Ma");
}

#[test]
fn extra_padding_is_rejected() {
    assert_eq!(decode("TQ===", false), Err(DecodeError::InvalidPadding));
    assert_eq!(decode("TQ=", false), Err(DecodeError::InvalidPadding));
}

#[test]
fn misplaced_padding_is_rejected() {
    assert_eq!(decode("T=Q=", false), Err(DecodeError::InvalidPadding));
}

#[test]
fn short_input_is_rejected() {
    assert_eq!(decode("A", false), Err(DecodeError::InvalidLength));
}
