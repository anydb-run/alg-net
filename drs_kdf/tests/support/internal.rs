mod salt;

use aok::{OK, Void};
use salt::SALT_A;

use super::{
  Error, HASH_LEN, PwHash, Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, alloc_and_hash,
  hash_with_scratch, hash_with_ver_salt, param, verify_with_scratch,
};

/// Scalar reference hash used to verify byte-exact parity against the SIMD path.
fn hash_with_scalar_ref(password: &[u8], ver: u8, salt: [u8; SALT_LEN]) -> Result<PwHash> {
  let param = param::resolve(ver).ok_or(Error::UnknownVer(ver))?;
  Ok(alloc_and_hash(password, param, salt, false))
}

#[test]
fn simd_matches_scalar_all_ver() -> Void {
  let case_li: [(u8, &[u8]); 4] = [
    (VER_V1, b""),
    (VER_V1, &[0x5Au8; 257]),
    (VER_V1_IMHF, b"correct horse battery staple"),
    (VER_V2, b"correct horse battery staple"),
  ];
  for (ver, pw) in case_li {
    let simd_out = hash_with_ver_salt(pw, ver, SALT_A)?;
    let scalar_out = hash_with_scalar_ref(pw, ver, SALT_A)?;
    assert_eq!(simd_out, scalar_out, "mismatch for ver={ver:#x}");
  }
  OK
}

#[test]
fn scratch_reuse_mismatch_and_zeroize() -> Void {
  let mut s4k = Scratch::<4096>::new();
  let direct = hash_with_ver_salt(b"reuse-me", VER_V1, SALT_A)?;
  let first = hash_with_scratch(b"reuse-me", VER_V1, SALT_A, &mut s4k)?;
  let second = hash_with_scratch(b"reuse-me", VER_V1, SALT_A, &mut s4k)?;
  assert_eq!(direct, first);
  assert_eq!(direct, second);
  assert!(verify_with_scratch(b"reuse-me", &first, &mut s4k));

  let imhf = hash_with_scratch(b"reuse-me", VER_V1_IMHF, SALT_A, &mut s4k)?;
  assert!(verify_with_scratch(b"reuse-me", &imhf, &mut s4k));

  // Mismatched scratch size is rejected cleanly.
  assert!(matches!(
    hash_with_scratch(b"reuse-me", VER_V2, SALT_A, &mut s4k),
    Err(Error::ScratchMismatch {
      expected: 16384,
      actual: 4096
    })
  ));
  let mut v2 = [0u8; HASH_LEN];
  v2[0] = VER_V2;
  assert!(!verify_with_scratch(b"reuse-me", &v2, &mut s4k));

  let is_zeroed = |scratch: &Scratch<4096>| scratch.buf.iter().flatten().all(|&word| word == 0);
  assert!(!is_zeroed(&s4k));
  s4k.zeroize();
  assert!(is_zeroed(&s4k));
  OK
}
