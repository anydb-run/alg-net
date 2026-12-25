//! Cryptographic primitives, random generators, SASLprep, and base64 helpers.

use core::{
  hint::black_box,
  str::from_utf8,
  sync::atomic::{Ordering, compiler_fence},
};
use std::borrow::Cow;

use base64::{Engine as _, prelude::BASE64_STANDARD};
use hmac::{Hmac, KeyInit as _, Mac as _};
use sha2::{Digest as _, Sha256};
use subtle::ConstantTimeEq as _;

use super::{
  SCRAM_KEY_LEN, SCRAM_MAX_NONCE_LEN, SCRAM_MAX_SALT_LEN, SCRAM_MAX_SIDE_NONCE_LEN,
  SCRAM_RAW_NONCE_LEN, SCRAM_SALT_LEN, ScramError, ScramResult,
};

const HMAC_BLOCK_LEN: usize = 64;

/// Generates a random raw server or client nonce.
pub fn random_nonce() -> ScramResult<[u8; SCRAM_RAW_NONCE_LEN]> {
  let mut nonce = [0_u8; SCRAM_RAW_NONCE_LEN];
  getrandom::fill(&mut nonce).map_err(|_| ScramError::Random)?;
  Ok(nonce)
}

/// Generates a random salt.
pub fn random_salt() -> ScramResult<[u8; SCRAM_SALT_LEN]> {
  let mut salt = [0_u8; SCRAM_SALT_LEN];
  getrandom::fill(&mut salt).map_err(|_| ScramError::Random)?;
  Ok(salt)
}

/// Zeroes a byte slice using a compiler fence and `black_box` to prevent dead-store elimination.
#[inline]
pub(crate) fn wipe_bytes(buf: &mut [u8]) {
  buf.fill(0);
  compiler_fence(Ordering::SeqCst);
  black_box(buf);
}

/// Computes the SHA-256 digest of `data`.
#[inline]
#[must_use]
pub(crate) fn sha256(data: &[u8]) -> [u8; SCRAM_KEY_LEN] {
  Sha256::digest(data).into()
}

/// Computes HMAC-SHA256 over concatenated `part_li`.
#[must_use]
pub(crate) fn hmac_sha256_parts(key: &[u8], part_li: &[&[u8]]) -> [u8; SCRAM_KEY_LEN] {
  let mut key_block = [0_u8; HMAC_BLOCK_LEN];
  if key.len() > HMAC_BLOCK_LEN {
    let mut digest: [u8; SCRAM_KEY_LEN] = Sha256::digest(key).into();
    key_block[..SCRAM_KEY_LEN].copy_from_slice(&digest);
    wipe_bytes(&mut digest);
  } else {
    key_block[..key.len()].copy_from_slice(key);
  }
  let mut mac = Hmac::<Sha256>::new(&key_block.into());
  wipe_bytes(&mut key_block);
  for part in part_li {
    mac.update(part);
  }
  mac.finalize().into_bytes().into()
}

/// Derives `SaltedPassword` with PBKDF2-HMAC-SHA256.
#[must_use]
pub(crate) fn pbkdf2_sha256(
  password: &[u8],
  salt: &[u8],
  iteration_count: u32,
) -> [u8; SCRAM_KEY_LEN] {
  let mut salted = [0_u8; SCRAM_KEY_LEN];
  pbkdf2::pbkdf2_hmac::<Sha256>(password, salt, iteration_count, &mut salted);
  salted
}

/// Constant-time equality check over byte slices.
#[inline]
#[must_use]
pub(crate) fn ct_eq(left: &[u8], right: &[u8]) -> bool {
  left.len() == right.len() && bool::from(left.ct_eq(right))
}

/// Applies SASLprep to a password, falling back to the raw bytes when the
/// password is not UTF-8 or contains characters prohibited by RFC 4013, which
/// matches PostgreSQL's `pg_saslprep` behavior.
pub(crate) fn prepared_password(password: &[u8]) -> Cow<'_, [u8]> {
  let Ok(text) = from_utf8(password) else {
    return Cow::Borrowed(password);
  };
  match stringprep::saslprep(text) {
    Ok(Cow::Borrowed(text)) => Cow::Borrowed(text.as_bytes()),
    Ok(Cow::Owned(text)) => Cow::Owned(text.into_bytes()),
    Err(_) => Cow::Borrowed(password),
  }
}

/// Whether a nonce only contains RFC 5802 printable characters (`0x21..=0x7e` excluding `,`)
/// and fits within `max_len`.
fn valid_nonce_with_max(nonce: &str, max_len: usize) -> bool {
  !nonce.is_empty()
    && nonce.len() <= max_len
    && nonce
      .bytes()
      .all(|byte| (0x21..=0x7e).contains(&byte) && byte != b',')
}

/// Whether a single-side (client or server) nonce is valid and within `SCRAM_MAX_SIDE_NONCE_LEN`.
pub(crate) fn valid_side_nonce(nonce: &str) -> bool {
  valid_nonce_with_max(nonce, SCRAM_MAX_SIDE_NONCE_LEN)
}

/// Whether a combined nonce is valid and within `SCRAM_MAX_NONCE_LEN`.
pub(crate) fn valid_nonce(nonce: &str) -> bool {
  valid_nonce_with_max(nonce, SCRAM_MAX_NONCE_LEN)
}

/// Whether a channel binding type name follows RFC 5802 (`1*(ALPHA / DIGIT / "." / "-")`).
pub(crate) fn valid_cb_name(name: &str) -> bool {
  !name.is_empty()
    && name
      .bytes()
      .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-')
}

/// Encodes `input` as standard base64.
pub(crate) fn base64_encode(input: impl AsRef<[u8]>) -> String {
  BASE64_STANDARD.encode(input)
}

/// Appends standard base64 encoding of `input` into `out`.
pub(crate) fn base64_encode_into(input: &[u8], out: &mut String) {
  BASE64_STANDARD.encode_string(input, out);
}

/// Decodes a base64 salt into a stack buffer and returns the valid length.
pub(crate) fn base64_decode_salt(
  input: &[u8],
  buf: &mut [u8; SCRAM_MAX_SALT_LEN],
) -> ScramResult<usize> {
  if input.is_empty() || input.len() > SCRAM_MAX_SALT_LEN.div_ceil(3) * 4 {
    return Err(ScramError::BadMessage);
  }
  let size = BASE64_STANDARD
    .decode_slice(input, buf)
    .map_err(|_| ScramError::Base64)?;
  if size == 0 {
    return Err(ScramError::BadMessage);
  }
  Ok(size)
}

/// Decodes a fixed-size base64 byte array.
pub(crate) fn base64_decode_array<const N: usize>(input: &[u8]) -> ScramResult<[u8; N]> {
  let mut buf = [0_u8; N];
  let size = BASE64_STANDARD
    .decode_slice(input, &mut buf)
    .map_err(|_| ScramError::Base64)?;
  if size != N {
    return Err(ScramError::Base64);
  }
  Ok(buf)
}
