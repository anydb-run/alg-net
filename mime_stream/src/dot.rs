use memchr::{memchr, memchr2};

use crate::{Error, Result};

/// SMTP RFC 5321 section 4.5.2 streaming dot-stuffing state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DotStuffer {
  at_line_start: bool,
  saw_cr: bool,
}

impl Default for DotStuffer {
  fn default() -> Self {
    Self::new()
  }
}

impl DotStuffer {
  pub const fn new() -> Self {
    Self {
      at_line_start: true,
      saw_cr: false,
    }
  }

  /// Stuff leading dots on each line and append output into `out` without
  /// intermediate heap allocation.
  pub fn push(&mut self, input: &[u8], out: &mut Vec<u8>) {
    let mut pos = 0usize;
    while pos < input.len() {
      if self.at_line_start {
        let b = input[pos];
        if b == b'.' {
          out.push(b'.');
          out.push(b'.');
          self.at_line_start = false;
          self.saw_cr = false;
          pos += 1;
          continue;
        }
        if b == b'\n' {
          out.push(b'\n');
          self.at_line_start = true;
          self.saw_cr = false;
          pos += 1;
          continue;
        }
        if b == b'\r' {
          out.push(b'\r');
          self.at_line_start = false;
          self.saw_cr = true;
          pos += 1;
          continue;
        }
        self.at_line_start = false;
        self.saw_cr = false;
      }

      if let Some(rel) = memchr(b'\n', &input[pos..]) {
        let end = pos + rel + 1;
        out.extend_from_slice(&input[pos..end]);
        self.at_line_start = true;
        self.saw_cr = false;
        pos = end;
      } else {
        let tail = &input[pos..];
        out.extend_from_slice(tail);
        self.saw_cr = tail.last() == Some(&b'\r');
        break;
      }
    }
  }

  /// Append the SMTP end-of-data terminator ending with `\r\n.\r\n`.
  ///
  /// When the preceding bytes already ended with a newline, only `.\r\n` is
  /// appended so empty and CRLF-terminated payloads round-trip cleanly.
  pub fn finish(&mut self, out: &mut Vec<u8>) {
    if self.at_line_start {
      out.extend_from_slice(b".\r\n");
    } else if self.saw_cr {
      out.extend_from_slice(b"\n.\r\n");
    } else {
      out.extend_from_slice(b"\r\n.\r\n");
    }
    self.at_line_start = true;
    self.saw_cr = false;
  }
}

/// Step result returned by [`DotUnstuffer::push`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DotStep {
  /// More input is required before reaching the terminating dot line.
  NeedMore { consumed: usize },
  /// Terminating dot line reached; `consumed` is the byte count taken from
  /// the latest `input` slice.
  Done { consumed: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnstuffState {
  LineStart,
  AfterDot,
  AfterDotCr,
  InLine,
  AfterCr,
  Done,
}

/// SMTP RFC 5321 section 4.5.2 streaming dot-unstuffing state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DotUnstuffer {
  state: UnstuffState,
}

impl Default for DotUnstuffer {
  fn default() -> Self {
    Self::new()
  }
}

impl DotUnstuffer {
  pub const fn new() -> Self {
    Self {
      state: UnstuffState::LineStart,
    }
  }

  /// Remove dot-stuffing and stop immediately after the terminating `.` line.
  pub fn push(&mut self, input: &[u8], out: &mut Vec<u8>) -> Result<DotStep> {
    let mut pos = 0usize;
    while pos < input.len() {
      match self.state {
        UnstuffState::Done => {
          return Ok(DotStep::Done { consumed: pos });
        }
        UnstuffState::LineStart => {
          let b = input[pos];
          pos += 1;
          match b {
            b'.' => self.state = UnstuffState::AfterDot,
            b'\r' => {
              out.push(b'\r');
              self.state = UnstuffState::AfterCr;
            }
            b'\n' => {
              out.push(b'\n');
              self.state = UnstuffState::LineStart;
            }
            _ => {
              out.push(b);
              self.state = UnstuffState::InLine;
            }
          }
        }
        UnstuffState::AfterDot => {
          let b = input[pos];
          pos += 1;
          match b {
            b'\r' => self.state = UnstuffState::AfterDotCr,
            b'\n' => {
              self.state = UnstuffState::Done;
              return Ok(DotStep::Done { consumed: pos });
            }
            _ => {
              // RFC 5321 section 4.5.2: drop the leading stuffed dot.
              out.push(b);
              self.state = UnstuffState::InLine;
            }
          }
        }
        UnstuffState::AfterDotCr => {
          let b = input[pos];
          pos += 1;
          if b == b'\n' {
            self.state = UnstuffState::Done;
            return Ok(DotStep::Done { consumed: pos });
          }
          return Err(Error::InvalidDotStream);
        }
        UnstuffState::AfterCr => {
          let b = input[pos];
          if b == b'\n' {
            out.push(b'\n');
            pos += 1;
          }
          self.state = UnstuffState::LineStart;
        }
        UnstuffState::InLine => {
          if let Some(rel) = memchr2(b'\r', b'\n', &input[pos..]) {
            let hit = pos + rel;
            out.extend_from_slice(&input[pos..=hit]);
            self.state = if input[hit] == b'\r' {
              UnstuffState::AfterCr
            } else {
              UnstuffState::LineStart
            };
            pos = hit + 1;
          } else {
            out.extend_from_slice(&input[pos..]);
            pos = input.len();
          }
        }
      }
    }

    if self.state == UnstuffState::Done {
      Ok(DotStep::Done { consumed: pos })
    } else {
      Ok(DotStep::NeedMore { consumed: pos })
    }
  }
}
