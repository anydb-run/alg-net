//! Minimal zero-copy ASN.1 DER reader for X.509 `SubjectPublicKeyInfo` extraction.

/// ASN.1 DER tag for `SEQUENCE`.
const TAG_SEQUENCE: u8 = 0x30;
/// ASN.1 DER tag for explicit `[0]` `version` in `TBSCertificate`.
const TAG_VERSION: u8 = 0xa0;

/// Extracts the full `SubjectPublicKeyInfo` DER TLV slice from an X.509 certificate.
///
/// Supports both X.509 v3 (with explicit `[0]` version) and v1/v2 certificates.
/// Returns `None` if `cert_der` is truncated, has trailing bytes after the outer
/// `Certificate` sequence, uses non-canonical DER lengths, or does not contain a
/// `SEQUENCE` at `tbsCertificate.subjectPublicKeyInfo`.
#[must_use]
pub fn extract_spki_der(cert_der: &[u8]) -> Option<&[u8]> {
  let mut outer = DerReader::new(cert_der);
  let (tag, cert_seq) = outer.tlv()?;
  if tag != TAG_SEQUENCE || !outer.is_empty() {
    return None;
  }
  let mut cert = DerReader::new(cert_seq);
  let (tag, tbs) = cert.tlv()?;
  if tag != TAG_SEQUENCE {
    return None;
  }
  let mut reader = DerReader::new(tbs);
  let (first_tag, _) = reader.tlv()?;
  if first_tag == TAG_VERSION {
    // Explicit [0] version present; consume serialNumber next.
    reader.tlv()?;
  }
  reader.tlv()?; // signature AlgorithmIdentifier
  reader.tlv()?; // issuer Name
  reader.tlv()?; // validity SEQUENCE
  reader.tlv()?; // subject Name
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
