#![cfg(feature = "auth")]

use smtp_codec::{decode_auth_plain, decode_b64_raw};

#[test]
fn auth_plain_valid_and_proxy_rejection() {
  // \0alice@example.test\0p@ss\x01
  assert_eq!(
    decode_auth_plain("AGFsaWNlQGV4YW1wbGUudGVzdABwQHNzAQ=="),
    Some((String::from("alice@example.test"), b"p@ss\x01".to_vec()))
  );

  // authzid == authcid is accepted.
  assert_eq!(
    decode_auth_plain("YWxpY2VAZXhhbXBsZS50ZXN0AGFsaWNlQGV4YW1wbGUudGVzdABzZWNyZXQ="),
    Some((String::from("alice@example.test"), b"secret".to_vec()))
  );

  // Proxy login (authzid != authcid: admin\0alice@example.test\0secret) must be rejected.
  assert_eq!(
    decode_auth_plain("YWRtaW4AYWxpY2VAZXhhbXBsZS50ZXN0AHNlY3JldA=="),
    None
  );

  // Empty authcid (\0\0secret) must be rejected.
  assert_eq!(decode_auth_plain("AABzZWNyZXQ="), None);

  // Non-UTF8 authcid (\0\xff\xfe\0secret) must be rejected.
  assert_eq!(decode_auth_plain("AP/+AHNlY3JldA=="), None);

  // Missing NUL delimiters or invalid base64 must be rejected.
  assert_eq!(decode_auth_plain("b25seS1vbmUtcGFydA=="), None);
  assert_eq!(decode_auth_plain("AGFsaWNl"), None);
  assert_eq!(decode_auth_plain("not-valid-base64!!!"), None);
  assert_eq!(decode_auth_plain("   "), None);
}

#[test]
fn b64_raw_decode() {
  assert_eq!(
    decode_b64_raw("  aGVsbG8gd29ybGQ= \r\n"),
    Some(b"hello world".to_vec())
  );
  assert_eq!(decode_b64_raw(""), None);
  assert_eq!(decode_b64_raw("   \t "), None);
  assert_eq!(decode_b64_raw("***"), None);
}
