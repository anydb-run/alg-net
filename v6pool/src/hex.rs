/// Lowercase ASCII hexadecimal lookup table.
pub(crate) const HEX_LOWER: &[u8; 16] = b"0123456789abcdef";

/// Decodes one ASCII hexadecimal digit into `0..16`.
#[inline]
pub(crate) const fn decode_hex(byte: u8) -> Option<u8> {
  match byte {
    b'0'..=b'9' => Some(byte - b'0'),
    b'a'..=b'f' => Some(byte - b'a' + 10),
    b'A'..=b'F' => Some(byte - b'A' + 10),
    _ => None,
  }
}
