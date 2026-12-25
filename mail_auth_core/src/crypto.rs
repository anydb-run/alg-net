//! Shared constant-time comparison, memory zeroization, and RFC 2104 HMAC-SHA256 primitives.

use core::{
  hint::black_box,
  sync::atomic::{Ordering, compiler_fence},
};

use sha2::{Digest, Sha256};

const SHA256_BLOCK_LEN: usize = 64;

/// Computes RFC 2104 HMAC-SHA256 over concatenated `parts` for an arbitrary-length `key`,
/// zeroizing intermediate key blocks and inner digests before returning.
pub(crate) fn hmac_sha256_slices(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
  let mut k_block = [0u8; SHA256_BLOCK_LEN];
  if key.len() > SHA256_BLOCK_LEN {
    let mut hashed: [u8; 32] = Sha256::digest(key).into();
    k_block[..32].copy_from_slice(&hashed);
    zeroize_bytes(&mut hashed);
  } else {
    k_block[..key.len()].copy_from_slice(key);
  }

  let mut ipad = [0x36u8; SHA256_BLOCK_LEN];
  let mut opad = [0x5cu8; SHA256_BLOCK_LEN];
  for idx in 0..SHA256_BLOCK_LEN {
    ipad[idx] ^= k_block[idx];
    opad[idx] ^= k_block[idx];
  }
  zeroize_bytes(&mut k_block);

  let mut inner = Sha256::new();
  inner.update(ipad);
  zeroize_bytes(&mut ipad);
  for part in parts {
    inner.update(part);
  }
  let mut inner_digest: [u8; 32] = inner.finalize().into();

  let mut outer = Sha256::new();
  outer.update(opad);
  zeroize_bytes(&mut opad);
  outer.update(inner_digest);
  zeroize_bytes(&mut inner_digest);

  outer.finalize().into()
}

/// Constant-time byte-slice equality check hardened against short-circuit optimization.
pub(crate) fn ct_eq(left: &[u8], right: &[u8]) -> bool {
  if left.len() != right.len() {
    return false;
  }
  let mut diff = 0u8;
  for (&a, &b) in left.iter().zip(right.iter()) {
    diff |= black_box(a ^ b);
  }
  black_box(diff) == 0
}

/// Constant-time ASCII case-insensitive byte-slice equality check.
pub(crate) fn ct_eq_ignore_ascii_case(left: &[u8], right: &[u8]) -> bool {
  if left.len() != right.len() {
    return false;
  }
  let mut diff = 0u8;
  for (&a, &b) in left.iter().zip(right.iter()) {
    diff |= black_box(a.to_ascii_uppercase() ^ b.to_ascii_uppercase());
  }
  black_box(diff) == 0
}

/// Overwrites `buf` with zeros using a compiler fence and `black_box` to prevent dead-store elimination.
pub(crate) fn zeroize_bytes(buf: &mut [u8]) {
  buf.fill(0);
  compiler_fence(Ordering::SeqCst);
  black_box(buf);
}
