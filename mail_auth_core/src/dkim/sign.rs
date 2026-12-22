//! DKIM signer (`send` feature) producing RFC 6376 / RFC 8463 `DKIM-Signature` headers.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use ihash::{HashMap, HashMapExt};
use sha2::{Digest, Sha256};

use crate::{
  dkim::{
    DkimCanon, DkimKey,
    canon::{feed_header, hash_body, lower_ascii_name, split_msg},
  },
  error::{Error, Result},
};

const DEFAULT_HEADER_LI: &[&str] = &[
  "from",
  "to",
  "cc",
  "subject",
  "date",
  "message-id",
  "reply-to",
  "mime-version",
  "content-type",
];

/// DKIM message signer supporting RSA-2048-SHA256 and Ed25519-SHA256.
#[derive(Debug, Clone)]
pub struct DkimSigner {
  key: DkimKey,
  domain: String,
  selector: String,
  header_canon: DkimCanon,
  body_canon: DkimCanon,
  header_li: Vec<String>,
  timestamp: Option<u64>,
  expire: Option<u64>,
  body_limit: Option<usize>,
}

impl DkimSigner {
  /// Creates a new signer with default `relaxed/relaxed` canonicalization and standard headers.
  pub fn new(domain: impl Into<String>, selector: impl Into<String>, key: DkimKey) -> Self {
    Self {
      key,
      domain: domain.into(),
      selector: selector.into(),
      header_canon: DkimCanon::Relaxed,
      body_canon: DkimCanon::Relaxed,
      header_li: DEFAULT_HEADER_LI.iter().map(|s| (*s).to_owned()).collect(),
      timestamp: None,
      expire: None,
      body_limit: None,
    }
  }

  /// Sets header and body canonicalization modes.
  pub fn with_canon(mut self, header: DkimCanon, body: DkimCanon) -> Self {
    self.header_canon = header;
    self.body_canon = body;
    self
  }

  /// Overrides the list of header names to sign (lowercased internally).
  pub fn with_header_li(mut self, header_li: impl IntoIterator<Item = impl Into<String>>) -> Self {
    self.header_li = header_li
      .into_iter()
      .map(|s| s.into().to_ascii_lowercase())
      .collect();
    self
  }

  /// Sets optional `t=` signing timestamp (Unix seconds).
  pub fn with_timestamp(mut self, ts: u64) -> Self {
    self.timestamp = Some(ts);
    self
  }

  /// Sets optional `x=` expiration timestamp (Unix seconds).
  pub fn with_expire(mut self, exp: u64) -> Self {
    self.expire = Some(exp);
    self
  }

  /// Sets optional `l=` body byte length limit.
  pub fn with_body_limit(mut self, limit: usize) -> Self {
    self.body_limit = Some(limit);
    self
  }

  /// Returns the signer's DNS TXT value for publishing under `<selector>._domainkey.<domain>`.
  pub fn dkim_txt_value(&self) -> Result<String> {
    self.key.dkim_txt_value()
  }

  /// Signs a raw RFC 5322 message and returns the complete `DKIM-Signature: ...` header line
  /// (without trailing CRLF).
  pub fn sign(&self, raw_msg: &[u8]) -> Result<String> {
    let (msg_header_li, body) = split_msg(raw_msg);

    // Map lowercase header name -> list of raw header lines in message order.
    let mut bucket_map: HashMap<Vec<u8>, Vec<&[u8]>> = HashMap::new();
    for hdr in &msg_header_li {
      bucket_map
        .entry(lower_ascii_name(hdr.name))
        .or_default()
        .push(hdr.line);
    }

    // Consume headers bottom-up per RFC 6376 section 5.4.2.
    let mut selected_name_li: Vec<&str> = Vec::with_capacity(self.header_li.len());
    let mut selected_line_li: Vec<&[u8]> = Vec::with_capacity(self.header_li.len());
    let mut saw_from = false;

    for name in &self.header_li {
      let key = name.as_bytes();
      if let Some(line_li) = bucket_map.get_mut(key)
        && let Some(line) = line_li.pop()
      {
        if name == "from" {
          saw_from = true;
        }
        selected_name_li.push(name.as_str());
        selected_line_li.push(line);
      }
    }

    if !saw_from {
      return Err(Error::HeaderMissing);
    }

    let bh = hash_body(body, self.body_canon, self.body_limit);
    let bh_b64 = STANDARD.encode(bh);
    let h_tag = selected_name_li.join(":");

    let mut header_prefix = format!(
      "DKIM-Signature: v=1; a={}; c={}/{}; d={}; s={}; h={}; bh={};",
      self.key.alg().as_str(),
      self.header_canon.as_str(),
      self.body_canon.as_str(),
      self.domain,
      self.selector,
      h_tag,
      bh_b64,
    );
    if let Some(ts) = self.timestamp {
      header_prefix.push_str(&format!(" t={ts};"));
    }
    if let Some(exp) = self.expire {
      header_prefix.push_str(&format!(" x={exp};"));
    }
    if let Some(l) = self.body_limit {
      header_prefix.push_str(&format!(" l={l};"));
    }
    header_prefix.push_str(" b=");

    let mut hasher = Sha256::new();
    let mut scratch = Vec::with_capacity(256);
    for line in selected_line_li {
      feed_header(&mut hasher, line, self.header_canon, &mut scratch, true);
    }
    // RFC 6376 §3.7: DKIM-Signature header itself is hashed without trailing CRLF.
    feed_header(
      &mut hasher,
      header_prefix.as_bytes(),
      self.header_canon,
      &mut scratch,
      false,
    );

    let digest: [u8; 32] = hasher.finalize().into();
    let sig_byte_li = match &self.key {
      DkimKey::Rsa(rsa_key) => rsa_key.sign_sha256_digest(&digest)?,
      DkimKey::Ed25519(ed_key) => ed_key.sign_sha256_digest(&digest).to_vec(),
    };
    let sig_b64 = STANDARD.encode(&sig_byte_li);
    header_prefix.push_str(&sig_b64);
    Ok(header_prefix)
  }
}
