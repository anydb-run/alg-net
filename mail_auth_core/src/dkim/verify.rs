//! Zero-regex DKIM signature parsing and verification (`verify` feature).

use base64::{Engine as _, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature as EdSignature, VerifyingKey};
use ihash::{HashMap, HashMapExt, HashSet, HashSetExt};
use num_bigint_dig::BigUint;
use rsa::{PublicKey, pkcs8::DecodePublicKey, traits::PublicKeyParts};
use sha2::{Digest, Sha256};

use crate::{
  dkim::{
    DkimAlg, DkimCanon, ED25519_PUB_LEN, ED25519_SIG_LEN,
    canon::{feed_header, hash_body, lower_ascii_name, split_msg},
    rsa_pkcs1v15_sha256_verify,
  },
  error::{Error, Result},
};

/// Parsed DKIM-Signature header retaining original raw header line for canonicalized verification.
#[derive(Debug, Clone)]
pub struct DkimSignature<'a> {
  pub alg: DkimAlg,
  pub header_canon: DkimCanon,
  pub body_canon: DkimCanon,
  pub domain: &'a str,
  pub selector: &'a str,
  pub header_li: Vec<String>,
  pub body_hash: Vec<u8>,
  pub sig: Vec<u8>,
  pub body_limit: Option<usize>,
  pub timestamp: Option<u64>,
  pub expire: Option<u64>,
  pub identity: Option<&'a str>,
  pub raw_line: &'a str,
}

impl<'a> DkimSignature<'a> {
  /// Parses a `DKIM-Signature` header line (with or without leading `DKIM-Signature:`).
  pub fn parse(input: &'a str) -> Result<Self> {
    let trimmed = input.trim_end_matches(['\r', '\n']);
    let (raw_line, value) = match split_sig_header(trimmed) {
      Some(val) => (trimmed, val),
      None => return Err(Error::InvalidDkimTag),
    };

    let mut seen_tag: HashSet<String> = HashSet::new();
    let mut version: Option<&str> = None;
    let mut alg: Option<DkimAlg> = None;
    let mut header_canon = DkimCanon::Simple;
    let mut body_canon = DkimCanon::Simple;
    let mut domain: Option<&'a str> = None;
    let mut selector: Option<&'a str> = None;
    let mut header_li: Option<Vec<String>> = None;
    let mut body_hash: Option<Vec<u8>> = None;
    let mut sig: Option<Vec<u8>> = None;
    let mut body_limit: Option<usize> = None;
    let mut timestamp: Option<u64> = None;
    let mut expire: Option<u64> = None;
    let mut identity: Option<&'a str> = None;

    for part in value.split(';') {
      let part = trim_fws(part);
      if part.is_empty() {
        continue;
      }
      let (raw_name, raw_val) = part.split_once('=').ok_or(Error::InvalidDkimTag)?;
      let tag_name = trim_fws(raw_name);
      if tag_name.is_empty() {
        return Err(Error::InvalidDkimTag);
      }
      let tag_key = tag_name.to_ascii_lowercase();
      if !seen_tag.insert(tag_key.clone()) {
        return Err(Error::InvalidDkimTag);
      }
      let val = trim_fws(raw_val);

      match tag_key.as_str() {
        "v" => version = Some(val),
        "a" => alg = Some(DkimAlg::from_tag(val)?),
        "c" => {
          let (hc, bc) = parse_canon(val)?;
          header_canon = hc;
          body_canon = bc;
        }
        "d" => {
          if val.is_empty() {
            return Err(Error::InvalidDkimTag);
          }
          domain = Some(val);
        }
        "s" => {
          if val.is_empty() {
            return Err(Error::InvalidDkimTag);
          }
          selector = Some(val);
        }
        "h" => {
          let list: Vec<String> = val
            .split(':')
            .map(|h| strip_fws(h).to_ascii_lowercase())
            .filter(|h| !h.is_empty())
            .collect();
          if list.is_empty() || !list.iter().any(|h| h == "from") {
            return Err(Error::HeaderMissing);
          }
          header_li = Some(list);
        }
        "bh" => body_hash = Some(decode_b64_fws(val)?),
        "b" => sig = Some(decode_b64_fws(val)?),
        "l" => {
          let n = val.parse::<usize>().map_err(|_| Error::InvalidDkimTag)?;
          body_limit = Some(n);
        }
        "t" => {
          let n = val.parse::<u64>().map_err(|_| Error::InvalidDkimTag)?;
          timestamp = Some(n);
        }
        "x" => {
          let n = val.parse::<u64>().map_err(|_| Error::InvalidDkimTag)?;
          expire = Some(n);
        }
        "i" => identity = Some(val),
        _ => {}
      }
    }

    if version != Some("1") {
      return Err(Error::InvalidDkimTag);
    }

    Ok(Self {
      alg: alg.ok_or(Error::InvalidDkimTag)?,
      header_canon,
      body_canon,
      domain: domain.ok_or(Error::InvalidDkimTag)?,
      selector: selector.ok_or(Error::InvalidDkimTag)?,
      header_li: header_li.ok_or(Error::InvalidDkimTag)?,
      body_hash: body_hash.ok_or(Error::InvalidDkimTag)?,
      sig: sig.ok_or(Error::InvalidDkimTag)?,
      body_limit,
      timestamp,
      expire,
      identity,
      raw_line,
    })
  }
}

/// Parsed DKIM public key from DNS TXT record or raw key bytes.
#[derive(Debug, Clone)]
pub enum DkimPublicKey {
  Rsa { n: BigUint, e: BigUint },
  Ed25519(VerifyingKey),
}

impl DkimPublicKey {
  /// Parses a DKIM DNS TXT record (`v=DKIM1; k=rsa|ed25519; p=...`).
  pub fn parse_txt(txt: &str) -> Result<Self> {
    let mut alg_kind = "rsa";
    let mut p_val: Option<&str> = None;

    for part in txt.split(';') {
      let part = trim_fws(part);
      if part.is_empty() {
        continue;
      }
      let (raw_name, raw_val) = part.split_once('=').ok_or(Error::InvalidPublicKey)?;
      let name = trim_fws(raw_name).to_ascii_lowercase();
      let val = trim_fws(raw_val);
      match name.as_str() {
        "v" => {
          if !val.eq_ignore_ascii_case("DKIM1") {
            return Err(Error::InvalidPublicKey);
          }
        }
        "k" => alg_kind = val,
        "p" => p_val = Some(val),
        _ => {}
      }
    }

    let p_str = p_val.ok_or(Error::InvalidPublicKey)?;
    if p_str.is_empty() {
      // Empty p= indicates a revoked key (RFC 6376 §3.6.1).
      return Err(Error::InvalidPublicKey);
    }
    let key_byte_li = decode_b64_fws(p_str)?;

    if alg_kind.eq_ignore_ascii_case("rsa") {
      Self::from_raw(DkimAlg::Rsa2048Sha256, &key_byte_li)
    } else if alg_kind.eq_ignore_ascii_case("ed25519") {
      Self::from_raw(DkimAlg::Ed25519Sha256, &key_byte_li)
    } else {
      Err(Error::UnsupportedAlg)
    }
  }

  /// Constructs a public key from raw DER (RSA SPKI) or raw 32-byte key (Ed25519).
  pub fn from_raw(alg: DkimAlg, byte_li: &[u8]) -> Result<Self> {
    match alg {
      DkimAlg::Rsa2048Sha256 => {
        let pk = PublicKey::from_public_key_der(byte_li).map_err(|_| Error::InvalidPublicKey)?;
        let n = BigUint::from_bytes_be(&pk.n_bytes());
        let e = BigUint::from_bytes_be(&pk.e_bytes());
        Ok(Self::Rsa { n, e })
      }
      DkimAlg::Ed25519Sha256 => {
        let arr: [u8; ED25519_PUB_LEN] =
          byte_li.try_into().map_err(|_| Error::InvalidEd25519Key)?;
        let vk = VerifyingKey::from_bytes(&arr).map_err(|_| Error::InvalidEd25519Key)?;
        Ok(Self::Ed25519(vk))
      }
    }
  }
}

/// Verifies a parsed DKIM signature against `raw_msg` using a pre-parsed `DkimPublicKey`.
pub fn verify_dkim_signature(
  raw_msg: &[u8],
  sig: &DkimSignature<'_>,
  pub_key: &DkimPublicKey,
) -> Result<()> {
  let (msg_header_li, body) = split_msg(raw_msg);

  let computed_bh = hash_body(body, sig.body_canon, sig.body_limit);
  if !ct_eq(&computed_bh, &sig.body_hash) {
    return Err(Error::BodyHashMismatch);
  }

  let mut bucket_map: HashMap<Vec<u8>, Vec<&[u8]>> = HashMap::new();
  for hdr in &msg_header_li {
    bucket_map
      .entry(lower_ascii_name(hdr.name))
      .or_default()
      .push(hdr.line);
  }

  let mut hasher = Sha256::new();
  let mut scratch = Vec::with_capacity(256);
  for name in &sig.header_li {
    if let Some(line_li) = bucket_map.get_mut(name.as_bytes())
      && let Some(line) = line_li.pop()
    {
      feed_header(&mut hasher, line, sig.header_canon, &mut scratch, true);
    }
  }

  let stripped_sig_line = strip_b_tag_value(sig.raw_line)?;
  feed_header(
    &mut hasher,
    stripped_sig_line.as_bytes(),
    sig.header_canon,
    &mut scratch,
    false,
  );
  let digest: [u8; 32] = hasher.finalize().into();

  match (sig.alg, pub_key) {
    (DkimAlg::Rsa2048Sha256, DkimPublicKey::Rsa { n, e }) => {
      rsa_pkcs1v15_sha256_verify(n, e, &digest, &sig.sig)
    }
    (DkimAlg::Ed25519Sha256, DkimPublicKey::Ed25519(vk)) => {
      let arr: [u8; ED25519_SIG_LEN] = sig
        .sig
        .as_slice()
        .try_into()
        .map_err(|_| Error::InvalidSignature)?;
      let ed_sig = EdSignature::from_bytes(&arr);
      vk.verify_strict(&digest, &ed_sig)
        .map_err(|_| Error::SignatureMismatch)
    }
    _ => Err(Error::UnsupportedAlg),
  }
}

/// Verifies a parsed DKIM signature using a DNS TXT record value (`v=DKIM1; ...`).
pub fn verify_dkim_txt(raw_msg: &[u8], sig: &DkimSignature<'_>, txt: &str) -> Result<()> {
  let pub_key = DkimPublicKey::parse_txt(txt)?;
  verify_dkim_signature(raw_msg, sig, &pub_key)
}

/// Verifies a parsed DKIM signature using raw public key bytes (SPKI DER for RSA, 32B for Ed25519).
pub fn verify_dkim_raw(raw_msg: &[u8], sig: &DkimSignature<'_>, key_byte_li: &[u8]) -> Result<()> {
  let pub_key = DkimPublicKey::from_raw(sig.alg, key_byte_li)?;
  verify_dkim_signature(raw_msg, sig, &pub_key)
}

/// Locates the first `DKIM-Signature` header inside `raw_msg` and verifies it against `txt`.
pub fn verify_dkim_msg(raw_msg: &[u8], txt: &str) -> Result<()> {
  let (header_li, _) = split_msg(raw_msg);
  let sig_line = header_li
    .iter()
    .find(|h| h.name.eq_ignore_ascii_case(b"dkim-signature"))
    .ok_or(Error::HeaderMissing)?;
  let sig_str = std::str::from_utf8(sig_line.line).map_err(|_| Error::InvalidDkimTag)?;
  let sig = DkimSignature::parse(sig_str)?;
  verify_dkim_txt(raw_msg, &sig, txt)
}

fn split_sig_header(input: &str) -> Option<&str> {
  if let Some((name, val)) = input.split_once(':')
    && name.trim().eq_ignore_ascii_case("dkim-signature")
  {
    return Some(val);
  }
  None
}

fn parse_canon(val: &str) -> Result<(DkimCanon, DkimCanon)> {
  match val.split_once('/') {
    Some((hc, bc)) => Ok((
      DkimCanon::from_tag(trim_fws(hc))?,
      DkimCanon::from_tag(trim_fws(bc))?,
    )),
    None => Ok((DkimCanon::from_tag(val)?, DkimCanon::Simple)),
  }
}

/// Removes the value inside the `b=` tag while preserving everything else verbatim
/// for canonicalized signature hashing (RFC 6376 §3.7).
fn strip_b_tag_value(raw_line: &str) -> Result<String> {
  let colon = raw_line.find(':').ok_or(Error::InvalidDkimTag)?;
  let after_colon = colon + 1;
  let bytes = raw_line.as_bytes();
  let mut pos = after_colon;

  while pos < bytes.len() {
    let seg_end = bytes[pos..]
      .iter()
      .position(|&b| b == b';')
      .map_or(bytes.len(), |off| pos + off);
    let seg = &raw_line[pos..seg_end];
    if let Some(eq_off) = seg.find('=') {
      let name = trim_fws(&seg[..eq_off]);
      if name.eq_ignore_ascii_case("b") {
        let val_start = pos + eq_off + 1;
        let mut out = String::with_capacity(raw_line.len());
        out.push_str(&raw_line[..val_start]);
        out.push_str(&raw_line[seg_end..]);
        return Ok(out);
      }
    }
    if seg_end >= bytes.len() {
      break;
    }
    pos = seg_end + 1;
  }
  Err(Error::InvalidDkimTag)
}

fn decode_b64_fws(input: &str) -> Result<Vec<u8>> {
  let compact = strip_fws(input);
  STANDARD.decode(compact).map_err(|_| Error::InvalidBase64)
}

fn trim_fws(s: &str) -> &str {
  s.trim_matches(|c: char| matches!(c, ' ' | '\t' | '\r' | '\n'))
}

fn strip_fws(s: &str) -> String {
  s.chars()
    .filter(|c| !matches!(c, ' ' | '\t' | '\r' | '\n'))
    .collect()
}

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
  if a.len() != b.len() {
    return false;
  }
  let mut diff = 0u8;
  for (&x, &y) in a.iter().zip(b.iter()) {
    diff |= x ^ y;
  }
  diff == 0
}
