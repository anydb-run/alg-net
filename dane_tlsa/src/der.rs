//! Minimal zero-copy ASN.1 DER reader for X.509 `SubjectPublicKeyInfo` extraction.

/// ASN.1 DER tag for `INTEGER`.
const TAG_INTEGER: u8 = 0x02;
/// ASN.1 DER tag for `BIT STRING`.
const TAG_BIT_STRING: u8 = 0x03;
/// ASN.1 DER tag for `SEQUENCE`.
const TAG_SEQUENCE: u8 = 0x30;
/// ASN.1 DER tag for explicit `[0]` `version` in `TBSCertificate`.
const TAG_VERSION: u8 = 0xa0;

/// Extracts the full `SubjectPublicKeyInfo` DER TLV slice from an X.509 certificate.
///
/// Validates the outer `Certificate` sequence (`tbsCertificate`, `signatureAlgorithm`
/// `SEQUENCE`, non-empty `signatureValue` `BIT STRING`, and no trailing bytes), the
/// required `TBSCertificate` prefix tags (`version` `[0]` wrapping `INTEGER` when
/// present, `serialNumber` `INTEGER`, and `signature`/`issuer`/`validity`/`subject`
/// `SEQUENCE`s), and canonical DER lengths.
///
/// Returns `None` if `cert_der` is truncated, malformed, or fails any tag or framing
/// check.
#[must_use]
pub fn extract_spki_der(cert_der: &[u8]) -> Option<&[u8]> {
  let mut outer = DerReader::new(cert_der);
  let (tag, cert_seq) = outer.tlv()?;
  if tag != TAG_SEQUENCE || !outer.is_empty() {
    return None;
  }

  let mut cert = DerReader::new(cert_seq);
  let (tbs_tag, tbs) = cert.tlv()?;
  if tbs_tag != TAG_SEQUENCE {
    return None;
  }
  let (sig_alg_tag, _) = cert.tlv()?;
  if sig_alg_tag != TAG_SEQUENCE {
    return None;
  }
  let (sig_val_tag, sig_val) = cert.tlv()?;
  if sig_val_tag != TAG_BIT_STRING || sig_val.is_empty() || !cert.is_empty() {
    return None;
  }

  let mut reader = DerReader::new(tbs);
  let (first_tag, first_val) = reader.tlv()?;
  if first_tag == TAG_VERSION {
    let mut ver = DerReader::new(first_val);
    let (ver_tag, ver_val) = ver.tlv()?;
    if ver_tag != TAG_INTEGER || ver_val.is_empty() || !ver.is_empty() {
      return None;
    }
    let (ser_tag, ser_val) = reader.tlv()?;
    if ser_tag != TAG_INTEGER || ser_val.is_empty() {
      return None;
    }
  } else if first_tag != TAG_INTEGER || first_val.is_empty() {
    return None;
  }

  for _ in 0..4 {
    let (field_tag, _) = reader.tlv()?;
    if field_tag != TAG_SEQUENCE {
      return None;
    }
  }

  let (spki_tag, spki_tlv) = reader.tlv_with_header()?;
  (spki_tag == TAG_SEQUENCE).then_some(spki_tlv)
}

struct DerReader<'a> {
  buf: &'a [u8],
}

impl<'a> DerReader<'a> {
  #[inline]
  const fn new(buf: &'a [u8]) -> Self {
    Self { buf }
  }

  #[inline]
  const fn is_empty(&self) -> bool {
    self.buf.is_empty()
  }

  fn tlv(&mut self) -> Option<(u8, &'a [u8])> {
    let (&tag, rest) = self.buf.split_first()?;
    let (len, rest) = der_len(rest)?;
    let (val, rest) = rest.split_at_checked(len)?;
    self.buf = rest;
    Some((tag, val))
  }

  fn tlv_with_header(&mut self) -> Option<(u8, &'a [u8])> {
    let start = self.buf;
    let (&tag, rest) = self.buf.split_first()?;
    let (len, rest) = der_len(rest)?;
    let (_val, tail) = rest.split_at_checked(len)?;
    let total = start.len() - tail.len();
    self.buf = tail;
    Some((tag, &start[..total]))
  }
}

fn der_len(buf: &[u8]) -> Option<(usize, &[u8])> {
  let (&first, rest) = buf.split_first()?;
  if first & 0x80 == 0 {
    return Some((usize::from(first), rest));
  }
  let cnt = usize::from(first & 0x7f);
  if cnt == 0 || cnt > 4 {
    return None;
  }
  let (head, rest) = rest.split_at_checked(cnt)?;
  // Enforce minimal canonical DER length encoding without leading zero octets.
  if *head.first()? == 0 {
    return None;
  }
  let len = head
    .iter()
    .fold(0usize, |acc, &b| (acc << 8) | usize::from(b));
  if len < 0x80 {
    return None;
  }
  Some((len, rest))
}
