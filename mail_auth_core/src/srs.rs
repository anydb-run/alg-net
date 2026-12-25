//! RFC-style Sender Rewriting Scheme (`SRS0` and `SRS1`) with HMAC-SHA256 tags
//! and rollover-safe day timestamps.

use sha2::{Digest, Sha256};

use crate::error::{Error, Result};

/// Maximum SMTP local-part length enforced by RFC 5321 §4.5.3.1.1.
const MAX_LOCAL_PART_LEN: usize = 64;
/// Base32 alphabet (`A..Z`, `2..7`) for compact DNS-safe timestamps and MAC tags.
const BASE32_ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
/// Length of truncated HMAC tag in base32 characters (`8 * 5 = 40` bits).
const SRS_HASH_LEN: usize = 8;
/// Length of day-granularity timestamp in base32 characters (`2 * 5 = 10` bits = 1024 days).
const SRS_TS_LEN: usize = 2;
/// Seconds per UTC day.
const SECS_PER_DAY: u64 = 86_400;
/// Base32 modular timestamp period (`2^10 = 1024` days).
const TS_MODULUS: u16 = 1024;

/// Single-hop (`SRS0`) and chained (`SRS1`) Sender Rewriting Scheme codec.
#[derive(Clone)]
pub struct SrsCodec {
  primary_secret: Vec<u8>,
  prev_secret_li: Vec<Vec<u8>>,
}

impl std::fmt::Debug for SrsCodec {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("SrsCodec")
      .field("primary_len", &self.primary_secret.len())
      .field("prev_cnt", &self.prev_secret_li.len())
      .finish()
  }
}

impl SrsCodec {
  /// Constructs a codec with the active signing secret.
  pub fn new(primary_secret: &[u8]) -> Result<Self> {
    if primary_secret.is_empty() {
      return Err(Error::SrsInvalid("empty secret"));
    }
    Ok(Self {
      primary_secret: primary_secret.to_vec(),
      prev_secret_li: Vec::new(),
    })
  }

  /// Registers retired secrets accepted only when reversing existing SRS addresses.
  pub fn with_previous_secrets(mut self, secrets: &[&[u8]]) -> Self {
    self.prev_secret_li = secrets
      .iter()
      .filter(|s| !s.is_empty())
      .map(|s| (*s).to_vec())
      .collect();
    self
  }

  /// Rewrites `orig_sender` (`local@domain`) onto `srs_domain` at `now_unix_sec`.
  ///
  /// - Plain senders produce `SRS0=<HASH>=<TT>=<domain>=<local>@<srs_domain>`.
  /// - Existing `SRS0=...` senders produce `SRS1=<HASH>=<first_hop>==<rest>@<srs_domain>`.
  /// - Existing `SRS1=...` senders preserve the first-hop domain and re-HMAC with the local secret.
  pub fn forward(&self, orig_sender: &str, srs_domain: &str, now_unix_sec: u64) -> Result<String> {
    let srs_domain = normalize_domain(srs_domain)?;
    let (local, domain) = split_addr(orig_sender)?;

    let out_local = if let Some(rest0) = strip_prefix_ignore_ascii_case(local, "SRS0=") {
      // Check basic SRS0 structure (`H=TT=dom=loc`) before embedding into SRS1.
      let mut parts = rest0.splitn(4, '=');
      let (Some(h), Some(tt), Some(d), Some(l)) =
        (parts.next(), parts.next(), parts.next(), parts.next())
      else {
        return Err(Error::SrsInvalid("malformed inner SRS0 address"));
      };
      if h.is_empty() || tt.len() != SRS_TS_LEN || d.is_empty() || l.is_empty() {
        return Err(Error::SrsInvalid("malformed inner SRS0 fields"));
      }
      let payload = format!("{domain}={rest0}");
      let tag = compute_tag(&self.primary_secret, &payload);
      format!("SRS1={tag}={domain}=={rest0}")
    } else if let Some(rest1) = strip_prefix_ignore_ascii_case(local, "SRS1=") {
      // SRS1=<old_hash>=<first_hop>==<srs0_rest>
      let (_, inner_after_hash) = rest1
        .split_once('=')
        .ok_or(Error::SrsInvalid("malformed inner SRS1 hash"))?;
      let (first_hop, srs0_rest) = inner_after_hash
        .split_once("==")
        .ok_or(Error::SrsInvalid("malformed inner SRS1 separator"))?;
      let first_hop = normalize_domain(first_hop)?;
      if srs0_rest.is_empty() {
        return Err(Error::SrsInvalid("empty inner SRS1 payload"));
      }
      let payload = format!("{first_hop}={srs0_rest}");
      let tag = compute_tag(&self.primary_secret, &payload);
      format!("SRS1={tag}={first_hop}=={srs0_rest}")
    } else {
      let tt = encode_ts(now_unix_sec);
      let payload = format!("{tt}={domain}={local}");
      let tag = compute_tag(&self.primary_secret, &payload);
      format!("SRS0={tag}={tt}={domain}={local}")
    };

    if out_local.len() > MAX_LOCAL_PART_LEN {
      return Err(Error::SrsInvalid("local part exceeds 64 octets"));
    }
    Ok(format!("{out_local}@{srs_domain}"))
  }

  /// Validates and reverses an SRS bounce recipient back to the previous hop or original sender.
  ///
  /// - Returns `Ok(None)` when `addr` is not an `SRS0=`/`SRS1=` address.
  /// - Returns `Err(Error::SrsInvalid(..))` when `addr` has an `SRS0=`/`SRS1=` prefix but fails
  ///   syntax, HMAC verification, or `max_age_days` timestamp bounds.
  pub fn reverse(
    &self,
    addr: &str,
    now_unix_sec: u64,
    max_age_days: u16,
  ) -> Result<Option<String>> {
    let (local, _) = split_addr(addr)?;
    if local.len() > MAX_LOCAL_PART_LEN {
      return Err(Error::SrsInvalid("local part exceeds 64 octets"));
    }

    if let Some(rest1) = strip_prefix_ignore_ascii_case(local, "SRS1=") {
      let (tag, after_hash) = rest1
        .split_once('=')
        .ok_or(Error::SrsInvalid("malformed SRS1 hash"))?;
      let (first_hop, srs0_rest) = after_hash
        .split_once("==")
        .ok_or(Error::SrsInvalid("malformed SRS1 separator"))?;
      if first_hop.is_empty() || srs0_rest.is_empty() {
        return Err(Error::SrsInvalid("empty SRS1 component"));
      }
      let payload = format!("{}={srs0_rest}", first_hop.to_ascii_lowercase());
      if !self.verify_tag(tag, &payload) {
        return Err(Error::SrsInvalid("SRS1 HMAC mismatch"));
      }
      return Ok(Some(format!("SRS0={srs0_rest}@{first_hop}")));
    }

    if let Some(rest0) = strip_prefix_ignore_ascii_case(local, "SRS0=") {
      let mut parts = rest0.splitn(4, '=');
      let (Some(tag), Some(tt), Some(orig_dom), Some(orig_loc)) =
        (parts.next(), parts.next(), parts.next(), parts.next())
      else {
        return Err(Error::SrsInvalid("malformed SRS0 fields"));
      };
      let orig_dom_clean = normalize_domain(orig_dom)?;
      if orig_loc.is_empty() || orig_loc.contains('@') {
        return Err(Error::SrsInvalid("invalid SRS0 local part"));
      }
      let ts = decode_ts(tt)?;
      if !is_ts_valid(ts, now_unix_sec, max_age_days) {
        return Err(Error::SrsInvalid("expired SRS0 timestamp"));
      }
      let payload = format!("{tt}={orig_dom_clean}={orig_loc}");
      let payload_raw = format!("{tt}={orig_dom}={orig_loc}");
      if !self.verify_tag(tag, &payload) && !self.verify_tag(tag, &payload_raw) {
        return Err(Error::SrsInvalid("SRS0 HMAC mismatch"));
      }
      return Ok(Some(format!("{orig_loc}@{orig_dom}")));
    }

    Ok(None)
  }

  fn verify_tag(&self, provided_tag: &str, payload: &str) -> bool {
    if provided_tag.len() != SRS_HASH_LEN {
      return false;
    }
    let expected = compute_tag(&self.primary_secret, payload);
    if ct_eq_ignore_ascii_case(provided_tag.as_bytes(), expected.as_bytes()) {
      return true;
    }
    for sec in &self.prev_secret_li {
      let candidate = compute_tag(sec, payload);
      if ct_eq_ignore_ascii_case(provided_tag.as_bytes(), candidate.as_bytes()) {
        return true;
      }
    }
    false
  }
}

fn split_addr(addr: &str) -> Result<(&str, &str)> {
  let trimmed = addr.trim();
  if trimmed.contains(['\r', '\n']) {
    return Err(Error::SrsInvalid("control newline in address"));
  }
  let (local, domain) = trimmed
    .rsplit_once('@')
    .ok_or(Error::SrsInvalid("missing '@' in address"))?;
  if local.is_empty() || domain.is_empty() || local.contains('@') {
    return Err(Error::SrsInvalid("invalid email address"));
  }
  Ok((local, domain))
}

fn normalize_domain(dom: &str) -> Result<String> {
  let clean = dom.trim().trim_end_matches('.');
  if clean.is_empty()
    || clean.len() > 255
    || !clean
      .bytes()
      .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
  {
    return Err(Error::SrsInvalid("invalid domain"));
  }
  Ok(clean.to_ascii_lowercase())
}

fn strip_prefix_ignore_ascii_case<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
  if s.len() >= prefix.len() && s[..prefix.len()].eq_ignore_ascii_case(prefix) {
    Some(&s[prefix.len()..])
  } else {
    None
  }
}

fn encode_ts(now_unix_sec: u64) -> String {
  let days = ((now_unix_sec / SECS_PER_DAY) % u64::from(TS_MODULUS)) as u16;
  let hi = usize::from((days >> 5) & 0x1f);
  let lo = usize::from(days & 0x1f);
  let mut out = String::with_capacity(SRS_TS_LEN);
  out.push(BASE32_ALPHABET[hi] as char);
  out.push(BASE32_ALPHABET[lo] as char);
  out
}

fn decode_ts(tt: &str) -> Result<u16> {
  let bytes = tt.as_bytes();
  if bytes.len() != SRS_TS_LEN {
    return Err(Error::SrsInvalid("invalid SRS timestamp length"));
  }
  let hi = decode_base32_char(bytes[0])?;
  let lo = decode_base32_char(bytes[1])?;
  Ok((u16::from(hi) << 5) | u16::from(lo))
}

fn decode_base32_char(b: u8) -> Result<u8> {
  let upper = b.to_ascii_uppercase();
  match upper {
    b'A'..=b'Z' => Ok(upper - b'A'),
    b'2'..=b'7' => Ok(26 + (upper - b'2')),
    _ => Err(Error::SrsInvalid("invalid base32 character")),
  }
}

fn is_ts_valid(ts_day: u16, now_unix_sec: u64, max_age_days: u16) -> bool {
  let now_day = ((now_unix_sec / SECS_PER_DAY) % u64::from(TS_MODULUS)) as u16;
  // Allow 1 day clock skew forward and up to `max_age_days` backward modulo 1024.
  let age = now_day.wrapping_add(TS_MODULUS).wrapping_sub(ts_day) % TS_MODULUS;
  let forward = ts_day.wrapping_add(TS_MODULUS).wrapping_sub(now_day) % TS_MODULUS;
  age <= max_age_days || forward <= 1
}

/// Pure RFC 2104 HMAC-SHA256 truncated to `SRS_HASH_LEN` lowercase/uppercase base32 chars.
fn compute_tag(secret: &[u8], payload: &str) -> String {
  let mac = hmac_sha256(secret, payload.as_bytes());
  // Encode first 5 bytes (40 bits) into 8 base32 chars.
  let val: u64 = (u64::from(mac[0]) << 32)
    | (u64::from(mac[1]) << 24)
    | (u64::from(mac[2]) << 16)
    | (u64::from(mac[3]) << 8)
    | u64::from(mac[4]);
  let mut out = String::with_capacity(SRS_HASH_LEN);
  for shift in (0..SRS_HASH_LEN).rev() {
    let idx = ((val >> (shift * 5)) & 0x1f) as usize;
    out.push(BASE32_ALPHABET[idx] as char);
  }
  out
}

/// RFC 2104 HMAC-SHA256.
pub(crate) fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
  const BLOCK: usize = 64;
  let mut k_block = [0u8; BLOCK];
  if key.len() > BLOCK {
    let hashed: [u8; 32] = Sha256::digest(key).into();
    k_block[..32].copy_from_slice(&hashed);
  } else {
    k_block[..key.len()].copy_from_slice(key);
  }

  let mut ipad = [0x36u8; BLOCK];
  let mut opad = [0x5cu8; BLOCK];
  for idx in 0..BLOCK {
    ipad[idx] ^= k_block[idx];
    opad[idx] ^= k_block[idx];
  }

  let mut inner = Sha256::new();
  inner.update(ipad);
  inner.update(msg);
  let inner_digest: [u8; 32] = inner.finalize().into();

  let mut outer = Sha256::new();
  outer.update(opad);
  outer.update(inner_digest);
  outer.finalize().into()
}

fn ct_eq_ignore_ascii_case(a: &[u8], b: &[u8]) -> bool {
  if a.len() != b.len() {
    return false;
  }
  let mut diff = 0u8;
  for (&x, &y) in a.iter().zip(b.iter()) {
    diff |= x.to_ascii_uppercase() ^ y.to_ascii_uppercase();
  }
  diff == 0
}
