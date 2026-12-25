use aok::{OK, Void};
use aws_sigv4::{
  ChecksumAlg, ChunkedConfig, ChunkedDecoder, EMPTY_SHA256_HEX, Error, derive_signing_key,
  hmac_sha256, sha256, sha256_hex,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use crc32c_simd::crc32c;
use crc32fast::hash as crc32_hash;
use pg_bytea::encode_hex;

fn sha1_digest(data: &[u8]) -> [u8; 20] {
  // Known-good FIPS 180-4 test digest for the fixed test payload or computed via reference helper.
  let mut state: [u32; 5] = [
    0x6745_2301,
    0xEFCD_AB89,
    0x98BA_DCFE,
    0x1032_5476,
    0xC3D2_E1F0,
  ];
  let bit_len = (data.len() as u64) * 8;
  let mut padded = data.to_vec();
  padded.push(0x80);
  while padded.len() % 64 != 56 {
    padded.push(0);
  }
  padded.extend_from_slice(&bit_len.to_be_bytes());
  for block in padded.as_chunks::<64>().0 {
    let mut w = [0_u32; 80];
    for (dst, chunk) in w.iter_mut().take(16).zip(block.as_chunks::<4>().0) {
      *dst = u32::from_be_bytes(*chunk);
    }
    for i in 16..80 {
      w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
    }
    let [mut a, mut b, mut c, mut d, mut e] = state;
    for (i, &word) in w.iter().enumerate() {
      let (f, k) = match i {
        0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999_u32),
        20..=39 => (b ^ c ^ d, 0x6ED9_EBA1_u32),
        40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC_u32),
        _ => (b ^ c ^ d, 0xCA62_C1D6_u32),
      };
      let t = a
        .rotate_left(5)
        .wrapping_add(f)
        .wrapping_add(e)
        .wrapping_add(k)
        .wrapping_add(word);
      e = d;
      d = c;
      c = b.rotate_left(30);
      b = a;
      a = t;
    }
    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
  }
  let mut out = [0_u8; 20];
  for (dst, w) in out.as_chunks_mut::<4>().0.iter_mut().zip(state) {
    *dst = w.to_be_bytes();
  }
  out
}

fn build_signed_trailer_stream(
  chunks: &[&[u8]],
  trailer_hdrs: &[ChecksumAlg],
  corrupt_trailer_sig: bool,
  corrupt_checksum: bool,
  omit_trailer_sig: bool,
) -> (ChunkedConfig, Vec<u8>) {
  let sk = b"chunked-test-secret";
  let date = "20261225";
  let amz_date = "20261225T120000Z";
  let scope = "20261225/us-east-1/s3/aws4_request";
  let k_signing = derive_signing_key(sk, date, "us-east-1", "s3");
  let seed_sig = sha256(b"seed-canonical-request");
  let mut prev_sig = encode_hex(&seed_sig);

  let mut wire = Vec::new();
  let mut full_body = Vec::new();
  for chunk in chunks {
    full_body.extend_from_slice(chunk);
    let sts = format!(
      "AWS4-HMAC-SHA256-PAYLOAD\n{amz_date}\n{scope}\n{prev_sig}\n{EMPTY_SHA256_HEX}\n{}",
      sha256_hex(chunk)
    );
    prev_sig = encode_hex(&hmac_sha256(&k_signing, sts.as_bytes()));
    wire.extend_from_slice(format!("{:x};chunk-signature={prev_sig}\r\n", chunk.len()).as_bytes());
    wire.extend_from_slice(chunk);
    wire.extend_from_slice(b"\r\n");
  }
  let sts0 = format!(
    "AWS4-HMAC-SHA256-PAYLOAD\n{amz_date}\n{scope}\n{prev_sig}\n{EMPTY_SHA256_HEX}\n{EMPTY_SHA256_HEX}"
  );
  prev_sig = encode_hex(&hmac_sha256(&k_signing, sts0.as_bytes()));
  wire.extend_from_slice(format!("0;chunk-signature={prev_sig}\r\n").as_bytes());

  let mut trailer_items: Vec<(String, String)> = Vec::new();
  for alg in trailer_hdrs {
    let raw_digest: Vec<u8> = if corrupt_checksum {
      vec![0_u8; alg.digest_len()]
    } else {
      match alg {
        ChecksumAlg::Crc32 => crc32_hash(&full_body).to_be_bytes().to_vec(),
        ChecksumAlg::Crc32c => crc32c(&full_body).to_be_bytes().to_vec(),
        ChecksumAlg::Sha1 => sha1_digest(&full_body).to_vec(),
        ChecksumAlg::Sha256 => sha256(&full_body).to_vec(),
      }
    };
    trailer_items.push((alg.header_name().to_owned(), STANDARD.encode(&raw_digest)));
  }
  trailer_items.sort_by(|a, b| a.0.cmp(&b.0));

  let mut canon = String::new();
  for (k, v) in &trailer_items {
    canon.push_str(&format!("{k}:{v}\n"));
    wire.extend_from_slice(format!("{k}:{v}\r\n").as_bytes());
  }
  let tr_sts = format!(
    "AWS4-HMAC-SHA256-TRAILER\n{amz_date}\n{scope}\n{prev_sig}\n{}",
    sha256_hex(canon.as_bytes())
  );
  let mut tr_sig = encode_hex(&hmac_sha256(&k_signing, tr_sts.as_bytes()));
  if corrupt_trailer_sig {
    tr_sig = "0".repeat(64);
  }
  if !omit_trailer_sig {
    wire.extend_from_slice(format!("x-amz-trailer-signature:{tr_sig}\r\n").as_bytes());
  }
  wire.extend_from_slice(b"\r\n");

  let trailer_decl = trailer_hdrs
    .iter()
    .map(|a| a.header_name())
    .collect::<Vec<_>>()
    .join(",");
  let cfg = ChunkedConfig::signed_trailer(trailer_decl, k_signing, amz_date, scope, seed_sig);
  (cfg, wire)
}

#[test]
fn signed_trailer_multi_checksum_byte_fragmentation() -> Void {
  let chunks: [&[u8]; 3] = [b"hello ", b"aws-chunked ", b"streaming trailers!"];
  let algs = [
    ChecksumAlg::Crc32c,
    ChecksumAlg::Sha256,
    ChecksumAlg::Crc32,
    ChecksumAlg::Sha1,
  ];
  let (cfg, wire) = build_signed_trailer_stream(&chunks, &algs, false, false, false);

  let mut decoder = ChunkedDecoder::new(cfg)?;
  let mut decoded = Vec::new();
  let mut done = false;
  // Feed 1 byte at a time to exercise every CRLF and header boundary split.
  for byte in &wire {
    let step = decoder.push(std::slice::from_ref(byte))?;
    decoded.extend_from_slice(&step.plain);
    done = step.done;
  }
  assert!(done);
  assert_eq!(decoded, b"hello aws-chunked streaming trailers!");
  let trailers = decoder.finish()?;
  assert_eq!(trailers.checksum_li.len(), 4);
  assert!(trailers.get("x-amz-checksum-crc32c").is_some());
  assert!(trailers.get("x-amz-checksum-sha256").is_some());
  OK
}

#[test]
fn signed_trailer_rejects_bad_digest_sig_and_trailing_bytes() -> Void {
  let chunks: [&[u8]; 1] = [b"payload-data"];
  let algs = [ChecksumAlg::Crc32c];

  // Tampered checksum digest.
  let (cfg_bad_ck, wire_bad_ck) = build_signed_trailer_stream(&chunks, &algs, false, true, false);
  let mut d1 = ChunkedDecoder::new(cfg_bad_ck)?;
  assert!(matches!(
    d1.push(&wire_bad_ck),
    Err(Error::TrailerDigestMismatch(_))
  ));

  // Tampered trailer signature.
  let (cfg_bad_sig, wire_bad_sig) = build_signed_trailer_stream(&chunks, &algs, true, false, false);
  let mut d2 = ChunkedDecoder::new(cfg_bad_sig)?;
  assert!(matches!(
    d2.push(&wire_bad_sig),
    Err(Error::SignatureDoesNotMatch(_))
  ));

  // Missing trailer signature.
  let (cfg_no_sig, wire_no_sig) = build_signed_trailer_stream(&chunks, &algs, false, false, true);
  let mut d3 = ChunkedDecoder::new(cfg_no_sig)?;
  assert!(matches!(
    d3.push(&wire_no_sig),
    Err(Error::SignatureDoesNotMatch(_))
  ));

  // Trailing bytes after terminator.
  let (cfg_ok, mut wire_extra) = build_signed_trailer_stream(&chunks, &algs, false, false, false);
  wire_extra.extend_from_slice(b"junk");
  let mut d4 = ChunkedDecoder::new(cfg_ok)?;
  assert!(matches!(
    d4.push(&wire_extra),
    Err(Error::InvalidChunked(_))
  ));
  OK
}

#[test]
fn unsigned_trailer_and_adversarial_framing_guards() -> Void {
  let body = b"unsigned-trailer-payload";
  let b64 = STANDARD.encode(crc32c(body).to_be_bytes());
  let mut wire = format!("{:x}\r\n", body.len()).into_bytes();
  wire.extend_from_slice(body);
  wire.extend_from_slice(format!("\r\n0\r\nx-amz-checksum-crc32c:{b64}\r\n\r\n").as_bytes());

  let mut dec = ChunkedDecoder::new(ChunkedConfig::unsigned_trailer("x-amz-checksum-crc32c"))?;
  let step = dec.push(&wire)?;
  assert!(step.done);
  assert_eq!(step.plain, body);
  let tr = dec.finish()?;
  assert_eq!(tr.get("x-amz-checksum-crc32c"), Some(b64.as_str()));

  // Overflow chunk lengths and invalid chunk size strings must never panic.
  for bad_hdr in [
    "ffffffffffffffff\r\nxx",
    "7fffffffffffffff\r\nxx",
    "+10\r\n",
    "\r\n",
    "xyz\r\n",
  ] {
    let mut d = ChunkedDecoder::new(ChunkedConfig::unsigned_trailer("x-amz-checksum-crc32c"))?;
    assert!(matches!(
      d.push(bad_hdr.as_bytes()),
      Err(Error::InvalidChunked(_))
    ));
  }

  // Missing zero-length terminating chunk on finish.
  let mut trunc = ChunkedDecoder::new(ChunkedConfig::unsigned_trailer("x-amz-checksum-crc32c"))?;
  let s = trunc.push(b"5\r\nhello\r\n")?;
  assert!(!s.done);
  assert_eq!(s.plain, b"hello");
  assert!(matches!(trunc.finish(), Err(Error::InvalidChunked(_))));

  // Missing/duplicate/unsupported x-amz-trailer headers rejected on construction.
  assert!(matches!(
    ChunkedDecoder::new(ChunkedConfig::unsigned_trailer("")),
    Err(Error::InvalidChunked(_))
  ));
  assert!(matches!(
    ChunkedDecoder::new(ChunkedConfig::unsigned_trailer(
      "x-amz-checksum-crc32,x-amz-checksum-crc32"
    )),
    Err(Error::InvalidChunked(_))
  ));
  assert!(matches!(
    ChunkedDecoder::new(ChunkedConfig::unsigned_trailer("x-amz-checksum-md5")),
    Err(Error::InvalidChunked(_))
  ));
  OK
}
