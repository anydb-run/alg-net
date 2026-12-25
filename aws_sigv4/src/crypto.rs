use core::sync::atomic::{Ordering, compiler_fence};

use hmac::{Hmac, KeyInit as _, Mac as _};
use pg_bytea::{decode_hex, encode_hex};
use sha2::{Digest as _, Sha256};
use subtle::ConstantTimeEq as _;

/// SHA-256 hex digest of an empty byte slice.
pub const EMPTY_SHA256_HEX: &str =
  "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

const HMAC_BLOCK_LEN: usize = 64;

fn wipe_bytes(buf: &mut [u8]) {
  buf.fill(0);
  compiler_fence(Ordering::SeqCst);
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

/// Computes HMAC-SHA256 over `data` using `key` of arbitrary length.
#[must_use]
pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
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
  mac.update(data);
  mac.finalize().into_bytes().into()
}

/// Constant-time equality check over byte slices.
#[inline]
#[must_use]
pub fn ct_eq(left: &[u8], right: &[u8]) -> bool {
  left.len() == right.len() && bool::from(left.ct_eq(right))
}

/// Parses a 64-character hexadecimal SHA-256 digest into 32 bytes.
#[must_use]
pub fn parse_sha256_hex(raw: &str) -> Option<[u8; 32]> {
  if raw.len() != 64 {
    return None;
  }
  let decoded = decode_hex(raw.as_bytes()).ok()?;
  decoded.try_into().ok()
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
