use std::mem;

use memchr::{memchr, memchr2};

use super::{ActivePart, BodySlice, FormEvent, FormFileMeta, FormState, MultipartFormParser};
use crate::{Error, Result, header::parse_content_disposition};

const MAX_BOUNDARY_LWS_BYTE: usize = 128;

impl MultipartFormParser {
  pub(super) fn charge_preamble(&mut self, add: usize) -> Result<()> {
    self.preamble_byte = self.preamble_byte.saturating_add(add);
    if self.preamble_byte > self.cfg.max_preamble_byte {
      return Err(Error::MalformedMime("missing multipart boundary"));
    }
    Ok(())
  }

  pub(super) fn step_preamble(
    &mut self,
    chunk: &[u8],
    pos: &mut usize,
    mut at_line_start: bool,
    mut pending_cr: bool,
  ) -> Result<()> {
    let first_delim_len = self.delim.len().saturating_sub(2);
    while *pos < chunk.len() {
      let b = *chunk.get(*pos).unwrap_or(&0);
      if at_line_start {
        let expected = self.delim.get(2 + self.tail.len()).copied();
        if expected == Some(b) {
          self.tail.push(b);
          *pos += 1;
          if self.tail.len() == first_delim_len {
            self.suffix_buf.clear();
            self.suffix_buf.extend_from_slice(&self.tail);
            self.tail.clear();
            self.state = FormState::BoundarySuffix {
              from_preamble: true,
              dash_pending: 0,
              lws_len: 0,
              pending_cr: false,
            };
            return Ok(());
          }
          continue;
        }
        let discarded = self.tail.len().saturating_add(1);
        self.tail.clear();
        self.charge_preamble(discarded)?;
        *pos += 1;
        if b == b'\n' {
          at_line_start = true;
          pending_cr = false;
        } else if b == b'\r' {
          at_line_start = false;
          pending_cr = true;
        } else {
          at_line_start = false;
          pending_cr = false;
        }
        continue;
      }

      if pending_cr {
        pending_cr = false;
        self.charge_preamble(1)?;
        *pos += 1;
        if b == b'\n' {
          at_line_start = true;
        } else if b == b'\r' {
          pending_cr = true;
        } else {
          at_line_start = false;
        }
        continue;
      }

      let rest = chunk.get(*pos..).unwrap_or(&[]);
      let Some(rel) = memchr2(b'\r', b'\n', rest) else {
        self.charge_preamble(rest.len())?;
        *pos = chunk.len();
        break;
      };
      self.charge_preamble(rel + 1)?;
      *pos += rel + 1;
      if rest.get(rel).copied() == Some(b'\r') {
        pending_cr = true;
      } else {
        at_line_start = true;
      }
    }
    self.state = FormState::Preamble {
      at_line_start,
      pending_cr,
    };
    Ok(())
  }

  pub(super) fn step_boundary_suffix(
    &mut self,
    chunk: &[u8],
    pos: &mut usize,
    from_preamble: bool,
    mut dash_pending: u8,
    mut lws_len: usize,
    mut pending_cr: bool,
  ) -> Result<Option<FormEvent<'static>>> {
    while let Some(&b) = chunk.get(*pos) {
      if pending_cr {
        if b == b'\n' {
          *pos += 1;
          return Ok(self.complete_boundary(dash_pending == 2));
        }
        return self.abort_boundary_suffix(from_preamble, true, b, pos);
      }

      if dash_pending == 1 {
        if b == b'-' {
          self.suffix_buf.push(b);
          dash_pending = 2;
          *pos += 1;
          continue;
        }
        return self.abort_boundary_suffix(from_preamble, false, b, pos);
      }

      if dash_pending == 0 && lws_len == 0 && b == b'-' {
        self.suffix_buf.push(b);
        dash_pending = 1;
        *pos += 1;
        continue;
      }

      if matches!(b, b' ' | b'\t') && lws_len < MAX_BOUNDARY_LWS_BYTE {
        self.suffix_buf.push(b);
        lws_len += 1;
        *pos += 1;
        continue;
      }

      if b == b'\r' {
        pending_cr = true;
        *pos += 1;
        continue;
      }

      if b == b'\n' {
        *pos += 1;
        return Ok(self.complete_boundary(dash_pending == 2));
      }

      return self.abort_boundary_suffix(from_preamble, false, b, pos);
    }

    self.state = FormState::BoundarySuffix {
      from_preamble,
      dash_pending,
      lws_len,
      pending_cr,
    };
    Ok(None)
  }

  fn complete_boundary(&mut self, closing: bool) -> Option<FormEvent<'static>> {
    self.suffix_buf.clear();
    if closing {
      self.state = FormState::Epilogue;
    } else {
      self.reset_part_header();
      self.state = FormState::PartHeader;
    }
    self.active_part.take().map(|part| match part {
      ActivePart::Text { name } => {
        let value = mem::take(&mut self.text_buf);
        self.text_total_byte = self.text_total_byte.saturating_add(value.len());
        FormEvent::TextField { name, value }
      }
      ActivePart::File => FormEvent::FileEnd,
    })
  }

  fn abort_boundary_suffix(
    &mut self,
    from_preamble: bool,
    had_pending_cr: bool,
    b: u8,
    pos: &mut usize,
  ) -> Result<Option<FormEvent<'static>>> {
    if from_preamble {
      let mut discarded = self.suffix_buf.len().saturating_add(1);
      if had_pending_cr {
        discarded = discarded.saturating_add(1);
      }
      self.suffix_buf.clear();
      self.charge_preamble(discarded)?;
      *pos += 1;
      self.state = if b == b'\n' {
        FormState::Preamble {
          at_line_start: true,
          pending_cr: false,
        }
      } else if b == b'\r' {
        FormState::Preamble {
          at_line_start: false,
          pending_cr: true,
        }
      } else {
        FormState::Preamble {
          at_line_start: false,
          pending_cr: false,
        }
      };
      return Ok(None);
    }

    self.emit_buf.clear();
    mem::swap(&mut self.emit_buf, &mut self.suffix_buf);
    if had_pending_cr {
      self.emit_buf.push(b'\r');
    }
    if b == b'\r' {
      self.tail.clear();
      self.tail.push(b'\r');
    } else {
      self.emit_buf.push(b);
    }
    *pos += 1;
    self.state = FormState::PartBody;
    Ok(None)
  }

  pub(super) fn step_part_header(
    &mut self,
    chunk: &[u8],
    pos: &mut usize,
  ) -> Result<Option<FormEvent<'static>>> {
    if self.header_pending_cr {
      self.header_pending_cr = false;
      if chunk.get(*pos).copied() == Some(b'\n') {
        self.charge_header_total(1)?;
        *pos += 1;
      }
      return self.finish_part_header_line();
    }

    let rest = chunk.get(*pos..).unwrap_or(&[]);
    let Some(rel) = memchr2(b'\r', b'\n', rest) else {
      self.push_header_bytes(rest)?;
      *pos = chunk.len();
      return Ok(None);
    };

    if rel > 0
      && let Some(head) = rest.get(..rel)
    {
      self.push_header_bytes(head)?;
    }
    let hit = rest.get(rel).copied().unwrap_or(b'\n');
    self.charge_header_total(1)?;
    *pos += rel + 1;
    if hit == b'\r' {
      if rest.get(rel + 1).copied() == Some(b'\n') {
        self.charge_header_total(1)?;
        *pos += 1;
        return self.finish_part_header_line();
      }
      if rel + 1 < rest.len() {
        return self.finish_part_header_line();
      }
      self.header_pending_cr = true;
      return Ok(None);
    }
    self.finish_part_header_line()
  }

  fn charge_header_total(&mut self, add: usize) -> Result<()> {
    self.header_total_byte = self.header_total_byte.saturating_add(add);
    if self.header_total_byte > self.cfg.max_header_total_byte {
      return Err(Error::HeaderTooLarge {
        limit: self.cfg.max_header_total_byte,
      });
    }
    Ok(())
  }

  fn push_header_bytes(&mut self, data: &[u8]) -> Result<()> {
    if self.line_buf.len().saturating_add(data.len()) > self.cfg.max_header_line_byte {
      return Err(Error::HeaderLineTooLong {
        limit: self.cfg.max_header_line_byte,
      });
    }
    self.charge_header_total(data.len())?;
    self.line_buf.extend_from_slice(data);
    Ok(())
  }

  fn finish_part_header_line(&mut self) -> Result<Option<FormEvent<'static>>> {
    if self.line_buf.is_empty() {
      return self.finish_part_headers();
    }
    let is_folded = matches!(self.line_buf.first().copied(), Some(b' ' | b'\t'));
    if is_folded {
      if !self.has_header_acc {
        return Err(Error::MalformedHeader("unexpected folded header line"));
      }
      let trimmed = trim_start_wsp(&self.line_buf);
      if !trimmed.is_empty() {
        self.header_acc.push(b' ');
        self.header_acc.extend_from_slice(trimmed);
      }
      self.line_buf.clear();
      return Ok(None);
    }

    self.flush_part_header_acc()?;
    self.header_acc.clear();
    self.header_acc.extend_from_slice(&self.line_buf);
    self.has_header_acc = true;
    self.line_buf.clear();
    Ok(None)
  }

  fn flush_part_header_acc(&mut self) -> Result<()> {
    if !self.has_header_acc {
      return Ok(());
    }
    self.has_header_acc = false;

    let Some(colon) = memchr(b':', &self.header_acc) else {
      return Err(Error::MalformedHeader("missing colon separator"));
    };
    if colon == 0 {
      return Err(Error::MalformedHeader("empty header name"));
    }

    let name = &self.header_acc[..colon];
    let raw_val = trim_wsp(&self.header_acc[colon + 1..]);
    let val = String::from_utf8_lossy(raw_val);
    if name.eq_ignore_ascii_case(b"Content-Disposition") {
      self.cur_disposition = Some(val.into_owned());
    } else if name.eq_ignore_ascii_case(b"Content-Type") {
      self.cur_content_type = Some(val.into_owned());
    }
    Ok(())
  }

  fn finish_part_headers(&mut self) -> Result<Option<FormEvent<'static>>> {
    self.flush_part_header_acc()?;
    let disp_raw = self
      .cur_disposition
      .take()
      .ok_or(Error::MalformedHeader("missing Content-Disposition header"))?;
    let cd = parse_content_disposition(&disp_raw);
    if cd.kind.as_deref() != Some("form-data") {
      return Err(Error::MalformedHeader("expected form-data disposition"));
    }
    let Some(name) = cd.field_name.filter(|n| !n.is_empty()) else {
      return Err(Error::MalformedHeader("missing form-data field name"));
    };
    let content_type = self.cur_content_type.take();
    self.reset_part_header();
    self.state = FormState::PartBody;

    if let Some(file_name) = cd.file_name {
      self.active_part = Some(ActivePart::File);
      Ok(Some(FormEvent::FileStart(FormFileMeta {
        name,
        file_name,
        content_type,
      })))
    } else {
      self.text_buf.clear();
      self.active_part = Some(ActivePart::Text { name });
      Ok(None)
    }
  }

  fn reset_part_header(&mut self) {
    self.line_buf.clear();
    self.header_pending_cr = false;
    self.header_total_byte = 0;
    self.header_acc.clear();
    self.has_header_acc = false;
    self.cur_disposition = None;
    self.cur_content_type = None;
  }

  pub(super) fn step_part_body(&mut self, chunk: &[u8], pos: &mut usize) -> Result<BodySlice> {
    if !self.tail.is_empty() {
      let rest = chunk.get(*pos..).unwrap_or(&[]);
      let need = self.delim.len().saturating_sub(self.tail.len());
      let take = need.min(rest.len());
      let k = self.tail.len();
      let mut mismatch = None;
      for m in 0..take {
        if rest.get(m).copied() != self.delim.get(k + m).copied() {
          mismatch = Some(m);
          break;
        }
      }
      if let Some(m) = mismatch {
        self.emit_buf.clear();
        mem::swap(&mut self.emit_buf, &mut self.tail);
        if let Some(prefix) = rest.get(..m) {
          self.emit_buf.extend_from_slice(prefix);
        }
        let bad = rest.get(m).copied().unwrap_or(0);
        if bad == b'\r' {
          self.tail.push(b'\r');
        } else {
          self.emit_buf.push(bad);
        }
        *pos += m + 1;
        return self
          .flush_emit_buf_as_event()
          .map(|opt| opt.unwrap_or(BodySlice::Continue));
      }

      if let Some(matched) = rest.get(..take) {
        self.tail.extend_from_slice(matched);
      }
      *pos += take;
      if self.tail.len() == self.delim.len() {
        self.suffix_buf.clear();
        mem::swap(&mut self.suffix_buf, &mut self.tail);
        self.state = FormState::BoundarySuffix {
          from_preamble: false,
          dash_pending: 0,
          lws_len: 0,
          pending_cr: false,
        };
        return Ok(BodySlice::Continue);
      }
      return Ok(BodySlice::NeedMore);
    }

    let start = *pos;
    let rest = chunk.get(start..).unwrap_or(&[]);
    let mut scan = 0usize;
    while scan < rest.len() {
      if rest.get(scan).copied() != Some(b'\r') {
        let Some(next_cr) = memchr(b'\r', rest.get(scan..).unwrap_or(&[])) else {
          scan = rest.len();
          break;
        };
        scan += next_cr;
      }
      let at_cr = rest.get(scan..).unwrap_or(&[]);
      if at_cr.starts_with(&self.delim) {
        break;
      }
      if self.delim.starts_with(at_cr) {
        break;
      }
      scan += 1;
    }

    if scan > 0 {
      *pos = start + scan;
      if let Some(data) = rest.get(..scan) {
        return self.accept_body_slice(start, start + scan, data);
      }
    }

    let at_cr = chunk.get(*pos..).unwrap_or(&[]);
    if at_cr.is_empty() {
      return Ok(BodySlice::NeedMore);
    }
    if at_cr.starts_with(&self.delim) {
      self.suffix_buf.clear();
      self.suffix_buf.extend_from_slice(&self.delim);
      *pos += self.delim.len();
      self.state = FormState::BoundarySuffix {
        from_preamble: false,
        dash_pending: 0,
        lws_len: 0,
        pending_cr: false,
      };
      return Ok(BodySlice::Continue);
    }
    if self.delim.starts_with(at_cr) {
      self.tail.extend_from_slice(at_cr);
      *pos = chunk.len();
      return Ok(BodySlice::NeedMore);
    }

    Ok(BodySlice::NeedMore)
  }

  fn accept_body_slice(&mut self, start: usize, end: usize, data: &[u8]) -> Result<BodySlice> {
    match &self.active_part {
      Some(ActivePart::File) => Ok(BodySlice::Chunk { start, end }),
      Some(ActivePart::Text { .. }) => {
        self.push_text_bytes(data)?;
        Ok(BodySlice::Continue)
      }
      None => Ok(BodySlice::Continue),
    }
  }

  pub(super) fn flush_emit_buf_as_event(&mut self) -> Result<Option<BodySlice>> {
    match &self.active_part {
      Some(ActivePart::File) => {
        if self.emit_buf.is_empty() {
          Ok(None)
        } else {
          Ok(Some(BodySlice::EmitBuf))
        }
      }
      Some(ActivePart::Text { .. }) => {
        let len = self.emit_buf.len();
        let next_total = self
          .text_total_byte
          .saturating_add(self.text_buf.len())
          .saturating_add(len);
        if next_total > self.cfg.max_text_total_byte {
          return Err(Error::FormTextTooLarge {
            limit: self.cfg.max_text_total_byte,
          });
        }
        self.text_buf.extend_from_slice(&self.emit_buf);
        self.emit_buf.clear();
        Ok(None)
      }
      None => {
        self.emit_buf.clear();
        Ok(None)
      }
    }
  }

  fn push_text_bytes(&mut self, data: &[u8]) -> Result<()> {
    let next_total = self
      .text_total_byte
      .saturating_add(self.text_buf.len())
      .saturating_add(data.len());
    if next_total > self.cfg.max_text_total_byte {
      return Err(Error::FormTextTooLarge {
        limit: self.cfg.max_text_total_byte,
      });
    }
    self.text_buf.extend_from_slice(data);
    Ok(())
  }
}

#[inline]
fn trim_start_wsp(raw: &[u8]) -> &[u8] {
  let idx = raw
    .iter()
    .position(|&b| !matches!(b, b' ' | b'\t'))
    .unwrap_or(raw.len());
  raw.get(idx..).unwrap_or(&[])
}

#[inline]
fn trim_wsp(raw: &[u8]) -> &[u8] {
  let s = trim_start_wsp(raw);
  let end = s
    .iter()
    .rposition(|&b| !matches!(b, b' ' | b'\t'))
    .map_or(0, |i| i + 1);
  s.get(..end).unwrap_or(&[])
}
