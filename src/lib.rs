//! Small, dependency-free base64 codec with standard and URL-safe alphabets.

use std::fmt;

const STANDARD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL_SAFE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Reasons decoding can fail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// The input length cannot represent a whole number of bytes.
    InvalidLength,
    /// A character outside the selected alphabet was found.
    InvalidCharacter { ch: char, index: usize },
    /// Padding was present but not in a valid position.
    InvalidPadding,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::InvalidLength => write!(f, "invalid base64 length"),
            DecodeError::InvalidCharacter { ch, index } => {
                write!(f, "invalid character {:?} at byte {}", ch, index)
            }
            DecodeError::InvalidPadding => write!(f, "invalid base64 padding"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// Encode bytes using the standard alphabet, or the URL-safe alphabet without padding.
pub fn encode(input: &[u8], url_safe: bool) -> String {
    let alphabet = if url_safe { URL_SAFE } else { STANDARD };
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(alphabet[((n >> 18) & 63) as usize] as char);
        out.push(alphabet[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(alphabet[((n >> 6) & 63) as usize] as char);
        } else if !url_safe {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(alphabet[(n & 63) as usize] as char);
        } else if !url_safe {
            out.push('=');
        }
    }
    out
}

/// Decode input using the selected alphabet. Padding is optional.
pub fn decode(input: &str, url_safe: bool) -> Result<Vec<u8>, DecodeError> {
    decode_with(input, url_safe)
}

/// Decode input while accepting either alphabet. Useful for conversion commands.
pub fn decode_any(input: &str) -> Result<Vec<u8>, DecodeError> {
    decode_with(input, false).or_else(|_| decode_with(input, true))
}

fn decode_with(input: &str, url_safe: bool) -> Result<Vec<u8>, DecodeError> {
    let bytes = input.as_bytes();
    let mut pad = 0;
    while pad < bytes.len() && bytes[bytes.len() - 1 - pad] == b'=' {
        pad += 1;
    }
    if pad > 2 {
        return Err(DecodeError::InvalidPadding);
    }
    let data = &bytes[..bytes.len() - pad];
    if data.contains(&b'=') {
        return Err(DecodeError::InvalidPadding);
    }
    if pad > 0 {
        if bytes.len() % 4 != 0 {
            return Err(DecodeError::InvalidPadding);
        }
        let rem = data.len() % 4;
        if (pad == 1 && rem != 3) || (pad == 2 && rem != 2) {
            return Err(DecodeError::InvalidPadding);
        }
    }
    if data.len() % 4 == 1 {
        return Err(DecodeError::InvalidLength);
    }
    let mut out = Vec::with_capacity(data.len() / 4 * 3 + 3);
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    for (index, &byte) in data.iter().enumerate() {
        let value = value_of(byte, url_safe).ok_or(DecodeError::InvalidCharacter {
            ch: byte as char,
            index,
        })? as u32;
        acc = (acc << 6) | value;
        bits += 6;
        while bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xff) as u8);
        }
        acc &= (1u32 << bits).wrapping_sub(1);
    }
    if bits > 0 && acc != 0 {
        return Err(DecodeError::InvalidPadding);
    }
    Ok(out)
}

fn value_of(byte: u8, url_safe: bool) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' if !url_safe => Some(62),
        b'/' if !url_safe => Some(63),
        b'-' if url_safe => Some(62),
        b'_' if url_safe => Some(63),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_padding_is_kept() {
        assert_eq!(encode(b"hello", false), "aGVsbG8=");
        assert_eq!(encode(b"hi", false), "aGk=");
        assert_eq!(encode(b"h", false), "aA==");
    }

    #[test]
    fn url_safe_padding_is_dropped() {
        assert_eq!(encode(b"hello", true), "aGVsbG8");
        assert_eq!(encode(b"hi", true), "aGk");
        assert_eq!(encode(b"h", true), "aA");
    }

    #[test]
    fn decodes_either_padding_style() {
        assert_eq!(decode("aGVsbG8=", false).unwrap(), b"hello");
        assert_eq!(decode("aGVsbG8", false).unwrap(), b"hello");
        assert_eq!(decode("aGVsbG8", true).unwrap(), b"hello");
    }

    #[test]
    fn rejects_bad_padding() {
        assert_eq!(decode("aGVsbG8==", false), Err(DecodeError::InvalidPadding));
        assert_eq!(decode("aG=sbG8", false), Err(DecodeError::InvalidPadding));
    }

    #[test]
    fn accepts_any_alphabet() {
        assert_eq!(decode_any("+/8=").unwrap(), vec![0xfb, 0xff]);
        assert_eq!(decode_any("-_8").unwrap(), vec![0xfb, 0xff]);
    }
}
