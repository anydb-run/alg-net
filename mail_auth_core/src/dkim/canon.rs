//! Zero-regex RFC 6376 header/body splitting and canonicalization.

use sha2::{Digest, Sha256};

use crate::dkim::DkimCanon;

/// Raw header pair preserving original name casing and raw value bytes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RawHeader<'a> {
  pub(crate) name: &'a [u8],
  /// Original header line without trailing CRLF/LF.
  pub(crate) line: &'a [u8],
}

/// Split a raw RFC 5322 message into header lines and body slice.
pub(crate) fn split_msg(raw: &[u8]) -> (Vec<RawHeader<'_>>, &[u8]) {
  let mut header_end = raw.len();
  let mut body_start = raw.len();
  let mut pos = 0;

  while pos < raw.len() {
    let line_end = raw[pos..]
      .iter()
      .position(|&b| b == b'\n')
      .map_or(raw.len(), |off| pos + off);
    let next_pos = (line_end + 1).min(raw.len());
    let line = trim_cr(&raw[pos..line_end]);
    if line.is_empty() {
      header_end = pos;
      body_start = next_pos;
      break;
    }
    pos = next_pos;
  }

  let header_block = &raw[..header_end];
  let body = &raw[body_start..];
  let header_li = parse_header_block(header_block);
  (header_li, body)
}

fn parse_header_block(block: &[u8]) -> Vec<RawHeader<'_>> {
  let mut out = Vec::new();
  let mut pos = 0;
  let mut cur_start: Option<usize> = None;
  let mut cur_end = 0usize;

  while pos < block.len() {
    let line_end = block[pos..]
      .iter()
      .position(|&b| b == b'\n')
      .map_or(block.len(), |off| pos + off);
    let next_pos = (line_end + 1).min(block.len());
    let raw_line = trim_cr(&block[pos..line_end]);

    if raw_line.first().is_some_and(|&b| b == b' ' || b == b'\t') {
      if cur_start.is_some() {
        cur_end = line_end;
      }
    } else {
      if let Some(start) = cur_start {
        push_header(&mut out, trim_cr(&block[start..cur_end]));
      }
      cur_start = Some(pos);
      cur_end = line_end;
    }
    pos = next_pos;
  }

  if let Some(start) = cur_start {
    push_header(&mut out, trim_cr(&block[start..cur_end]));
  }

  out
}

fn push_header<'a>(out: &mut Vec<RawHeader<'a>>, line: &'a [u8]) {
  if let Some(colon) = line.iter().position(|&b| b == b':') {
    let name = &line[..colon];
    out.push(RawHeader { name, line });
  }
}

#[inline]
fn trim_cr(line: &[u8]) -> &[u8] {
  line.strip_suffix(b"\r").unwrap_or(line)
}

/// Normalize header field name to lowercase ASCII without allocating extra copies
/// beyond the returned key string.
pub(crate) fn lower_ascii_name(name: &[u8]) -> Vec<u8> {
  let mut out = Vec::with_capacity(name.len());
  for &b in name {
    out.push(b.to_ascii_lowercase());
  }
  // Trim trailing WSP around name defensively
  while out.last().is_some_and(|&b| b == b' ' || b == b'\t') {
    out.pop();
  }
  out
}

/// Streaming body hasher supporting both RFC 6376 `relaxed` and `simple` body
/// canonicalization and optional `l=` body-length limit.
pub(crate) fn hash_body(body: &[u8], canon: DkimCanon, limit: Option<usize>) -> [u8; 32] {
  let slice = match limit {
    Some(l) => &body[..l.min(body.len())],
    None => body,
  };
  let mut hasher = Sha256::new();
  match canon {
    DkimCanon::Simple => hash_body_simple(slice, &mut hasher),
    DkimCanon::Relaxed => hash_body_relaxed(slice, &mut hasher),
  }
  hasher.finalize().into()
}

fn hash_body_simple(body: &[u8], hasher: &mut Sha256) {
  let mut empty_line_count = 0usize;
  let mut pos = 0usize;
  let mut wrote_any = false;

  while pos < body.len() {
    let line_end = body[pos..]
      .iter()
      .position(|&b| b == b'\n')
      .map_or(body.len(), |off| pos + off);
    let has_lf = line_end < body.len();
    let next_pos = if has_lf { line_end + 1 } else { body.len() };
    let line = trim_cr(&body[pos..line_end]);

    if line.is_empty() {
      empty_line_count += 1;
    } else {
      for _ in 0..empty_line_count {
        hasher.update(b"\r\n");
      }
      empty_line_count = 0;
      hasher.update(line);
      hasher.update(b"\r\n");
      wrote_any = true;
    }
    pos = next_pos;
  }

  // RFC 6376 §3.4.3: empty body canonicalizes to a single CRLF.
  if !wrote_any {
    hasher.update(b"\r\n");
  }
}

fn hash_body_relaxed(body: &[u8], hasher: &mut Sha256) {
  let mut empty_line_count = 0usize;
  let mut pos = 0usize;
  let mut line_buf = Vec::new();

  while pos < body.len() {
    let line_end = body[pos..]
      .iter()
      .position(|&b| b == b'\n')
      .map_or(body.len(), |off| pos + off);
    let has_lf = line_end < body.len();
    let next_pos = if has_lf { line_end + 1 } else { body.len() };
    let line = trim_cr(&body[pos..line_end]);

    line_buf.clear();
    let mut in_wsp = false;
    for &b in line {
      if b == b' ' || b == b'\t' {
        in_wsp = true;
      } else {
        if in_wsp {
          line_buf.push(b' ');
          in_wsp = false;
        }
        line_buf.push(b);
      }
    }
    // Trailing WSP is discarded (RFC 6376 §3.4.4).

    if line_buf.is_empty() {
      empty_line_count += 1;
    } else {
      for _ in 0..empty_line_count {
        hasher.update(b"\r\n");
      }
      empty_line_count = 0;
      hasher.update(&line_buf);
      hasher.update(b"\r\n");
    }
    pos = next_pos;
  }
  // Empty body in relaxed mode hashes zero bytes (RFC 6376 §3.4.4).
}

/// Canonicalize a single header line (without trailing CRLF).
pub(crate) fn canon_header(line: &[u8], canon: DkimCanon, out: &mut Vec<u8>) {
  match canon {
    DkimCanon::Simple => {
      // Preserve CRLF folding inside line, normalize bare LF to CRLF.
      let mut prev_cr = false;
      for &b in line {
        if b == b'\n' && !prev_cr {
          out.push(b'\r');
        }
        out.push(b);
        prev_cr = b == b'\r';
      }
    }
    DkimCanon::Relaxed => {
      let Some(colon) = line.iter().position(|&b| b == b':') else {
        return;
      };
      // Header name lowercased with trailing WSP removed.
      let mut name_end = colon;
      while name_end > 0 && (line[name_end - 1] == b' ' || line[name_end - 1] == b'\t') {
        name_end -= 1;
      }
      for &b in &line[..name_end] {
        out.push(b.to_ascii_lowercase());
      }
      out.push(b':');

      // Header value: unfold CRLF/LF, collapse WSP runs to single SP, trim both ends.
      let val = &line[colon + 1..];
      let mut started = false;
      let mut pending_wsp = false;
      for &b in val {
        if b == b'\r' || b == b'\n' {
          continue;
        }
        if b == b' ' || b == b'\t' {
          if started {
            pending_wsp = true;
          }
        } else {
          if pending_wsp {
            out.push(b' ');
            pending_wsp = false;
          }
          out.push(b);
          started = true;
        }
      }
    }
  }
}

/// Update `hasher` with canonicalized header line. Append CRLF when `with_crlf` is true.
pub(crate) fn feed_header(
  hasher: &mut Sha256,
  line: &[u8],
  canon: DkimCanon,
  buf: &mut Vec<u8>,
  with_crlf: bool,
) {
  buf.clear();
  canon_header(line, canon, buf);
  hasher.update(&*buf);
  if with_crlf {
    hasher.update(b"\r\n");
  }
}
