use core::{
  hint::black_box,
  sync::atomic::{Ordering, compiler_fence},
};

use hmac::{Hmac, KeyInit as _, Mac as _};
use pg_bytea::{encode_hex, hex_digit, write_hex_to};
use sha2::{Digest as _, Sha256};
use subtle::ConstantTimeEq as _;

/// SHA-256 hex digest of an empty byte slice.
pub const EMPTY_SHA256_HEX: &str =
  "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

const HMAC_BLOCK_LEN: usize = 64;

pub(crate) fn wipe_bytes(buf: &mut [u8]) {
  buf.fill(0);
  compiler_fence(Ordering::SeqCst);
  black_box(buf);
}

/// Computes the SHA-256 digest of `data`.
#[must_use]
pub fn sha256(data: &[u8]) -> [u8; 32] {
  Sha256::digest(data).into()
}

/// Computes the lowercase hexadecimal SHA-256 digest of `data`.
#[must_use]
pub fn sha256_hex(data: &[u8]) -> String {
  encode_hex(&sha256(data))
}

/// Encodes a 32-byte digest into a 64-byte lowercase hexadecimal stack array.
#[must_use]
pub(crate) fn encode_hex_32(bytes: &[u8; 32]) -> [u8; 64] {
  let mut out = [0_u8; 64];
  let mut cur = out.as_mut_slice();
  if write_hex_to(bytes, &mut cur).is_err() {
    out.fill(0);
  }
  out
}

/// Computes HMAC-SHA256 over concatenated `parts` using `key` of arbitrary length without heap allocation.
#[must_use]
pub(crate) fn hmac_sha256_parts(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
  let mut key_block = [0_u8; HMAC_BLOCK_LEN];
  if key.len() > HMAC_BLOCK_LEN {
    let mut hashed: [u8; 32] = Sha256::digest(key).into();
    key_block[..32].copy_from_slice(&hashed);
    wipe_bytes(&mut hashed);
  } else {
    key_block[..key.len()].copy_from_slice(key);
  }
  let mut mac = Hmac::<Sha256>::new(&key_block.into());
  wipe_bytes(&mut key_block);
  for part in parts {
    mac.update(part);
  }
  mac.finalize().into_bytes().into()
}

/// Computes HMAC-SHA256 over `data` using `key` of arbitrary length.
#[must_use]
pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
  hmac_sha256_parts(key, &[data])
}

/// Constant-time equality check over byte slices.
#[inline]
#[must_use]
pub fn ct_eq(left: &[u8], right: &[u8]) -> bool {
  left.len() == right.len() && bool::from(left.ct_eq(right))
}

/// Parses a 64-character hexadecimal SHA-256 digest into 32 bytes on the stack.
#[must_use]
pub fn parse_sha256_hex(raw: &str) -> Option<[u8; 32]> {
  let bytes = raw.as_bytes();
  if bytes.len() != 64 {
    return None;
  }
  let mut out = [0_u8; 32];
  for (dst, pair) in out.iter_mut().zip(bytes.as_chunks::<2>().0) {
    let hi = hex_digit(pair[0])?;
    let lo = hex_digit(pair[1])?;
    *dst = (hi << 4) | lo;
  }
  Some(out)
}

/// Derives the AWS SigV4 signing key `HMAC(HMAC(HMAC(HMAC("AWS4" + secret, date), region), service), "aws4_request")`.
#[must_use]
pub fn derive_signing_key(secret: &[u8], date: &str, region: &str, service: &str) -> [u8; 32] {
  let mut k_secret = Vec::with_capacity(4 + secret.len());
  k_secret.extend_from_slice(b"AWS4");
  k_secret.extend_from_slice(secret);
  let mut k_date = hmac_sha256(&k_secret, date.as_bytes());
  wipe_bytes(&mut k_secret);
  let mut k_region = hmac_sha256(&k_date, region.as_bytes());
  wipe_bytes(&mut k_date);
  let mut k_service = hmac_sha256(&k_region, service.as_bytes());
  wipe_bytes(&mut k_region);
  let k_signing = hmac_sha256(&k_service, b"aws4_request");
  wipe_bytes(&mut k_service);
  k_signing
}
