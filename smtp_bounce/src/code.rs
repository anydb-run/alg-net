//! RFC 3463 enhanced mail system status code (`X.Y.Z`) parser and representation.

use core::fmt;

/// Parsed RFC 3463 enhanced status code (`class.subject.detail`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EnhancedCode {
  /// Status class: `2` (success), `4` (persistent transient), or `5` (permanent).
  pub class: u8,
  /// Status subject (`0..=999`).
  pub subject: u16,
  /// Status detail (`0..=999`).
  pub detail: u16,
}

impl EnhancedCode {
  /// Constructs a validated RFC 3463 enhanced status code.
  #[inline]
  #[must_use]
  pub const fn new(class: u8, subject: u16, detail: u16) -> Option<Self> {
    if matches!(class, 2 | 4 | 5) && subject <= 999 && detail <= 999 {
      Some(Self {
        class,
        subject,
        detail,
      })
    } else {
      None
    }
  }

  /// Parses the first RFC 3463 enhanced status code (`X.Y.Z` where `X` is `2`, `4`, or `5`).
  #[must_use]
  pub fn parse(text: &str) -> Option<Self> {
    for token in text.split(|ch: char| {
      ch.is_ascii_whitespace()
        || matches!(
          ch,
          '[' | ']' | '(' | ')' | ',' | ';' | '<' | '>' | ':' | '=' | '/' | '-' | '"' | '\''
        )
    }) {
      let trimmed = token.trim_matches(|ch: char| !ch.is_ascii_alphanumeric());
      let mut parts = trimmed.split('.');
      let (Some(a), Some(b), Some(c), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
      else {
        continue;
      };
      if a.len() != 1
        || b.is_empty()
        || b.len() > 3
        || c.is_empty()
        || c.len() > 3
        || !a.bytes().all(|byte| byte.is_ascii_digit())
        || !b.bytes().all(|byte| byte.is_ascii_digit())
        || !c.bytes().all(|byte| byte.is_ascii_digit())
      {
        continue;
      }
      let Ok(class) = a.parse::<u8>() else {
        continue;
      };
      let (Ok(subject), Ok(detail)) = (b.parse::<u16>(), c.parse::<u16>()) else {
        continue;
      };
      if let Some(code) = Self::new(class, subject, detail) {
        return Some(code);
      }
    }
    None
  }

  /// Returns the `(class, subject, detail)` tuple.
  #[inline]
  #[must_use]
  pub const fn as_tuple(self) -> (u8, u16, u16) {
    (self.class, self.subject, self.detail)
  }

  /// Returns `true` when `class == 2` (success).
  #[inline]
  #[must_use]
  pub const fn is_success(self) -> bool {
    self.class == 2
  }

  /// Returns `true` when `class == 4` (persistent transient failure).
  #[inline]
  #[must_use]
  pub const fn is_transient(self) -> bool {
    self.class == 4
  }

  /// Returns `true` when `class == 5` (permanent failure).
  #[inline]
  #[must_use]
  pub const fn is_permanent(self) -> bool {
    self.class == 5
  }
}

impl fmt::Display for EnhancedCode {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}.{}.{}", self.class, self.subject, self.detail)
  }
}

impl From<EnhancedCode> for (u8, u16, u16) {
  #[inline]
  fn from(code: EnhancedCode) -> Self {
    code.as_tuple()
  }
}

/// Parses an RFC 3463 enhanced status code (`X.Y.Z` where `X` is `2`, `4`, or `5`).
#[inline]
#[must_use]
pub fn parse_enhanced_code(text: &str) -> Option<(u8, u16, u16)> {
  EnhancedCode::parse(text).map(EnhancedCode::as_tuple)
}

/// Determines whether an SMTP reply or enhanced status code indicates a permanent (`5xx`) failure.
#[inline]
#[must_use]
pub(crate) const fn is_permanent_status(
  smtp_code: Option<u16>,
  enhanced: Option<(u8, u16, u16)>,
) -> bool {
  match (smtp_code, enhanced) {
    (Some(code), _) if code >= 500 => true,
    (Some(code), _) if code >= 400 => false,
    (None, Some((5, ..))) => true,
    (None, Some((4, ..))) => false,
    _ => false,
  }
}
