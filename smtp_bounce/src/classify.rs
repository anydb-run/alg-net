//! Zero-regex, zero-allocation SMTP bounce semantic classifier.

use crate::code::{EnhancedCode, is_permanent_status, parse_enhanced_code};

/// Semantic bounce classification guiding retry, batch splitting, and source switching.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BounceClass {
  /// Recipient mailbox does not exist or address syntax/routing permanently failed.
  InvalidRecipient,
  /// Recipient mailbox is over storage quota.
  MailboxFull,
  /// Message exceeds receiver size or policy quota limits.
  QuotaExceeded,
  /// Rejected due to spam content or authentication policy (SPF/DKIM/DMARC).
  SpamBlock,
  /// Rejected due to sender IP address reputation or blocklist listing.
  IpReputation,
  /// Rejected due to missing/invalid PTR (rDNS) or FCrDNS/HELO alignment.
  RdnsRejected,
  /// STARTTLS or TLS certificate verification failed.
  TlsError,
  /// Per-session recipient count exceeded (`4.5.3` / `5.5.3`).
  TooManyRecipients,
  /// Sender exceeded connection/message rate limits or greylisting.
  RateLimited,
  /// DNS lookup (`NXDOMAIN`, missing MX, SERVFAIL) failed.
  DnsFailure,
  /// Other transient `4xx` failure.
  TransientOther,
  /// Other permanent `5xx` failure.
  PermanentOther,
}

impl BounceClass {
  /// All 12 semantic bounce classes in canonical order.
  pub const ALL: [Self; 12] = [
    Self::InvalidRecipient,
    Self::MailboxFull,
    Self::QuotaExceeded,
    Self::SpamBlock,
    Self::IpReputation,
    Self::RdnsRejected,
    Self::TlsError,
    Self::TooManyRecipients,
    Self::RateLimited,
    Self::DnsFailure,
    Self::TransientOther,
    Self::PermanentOther,
  ];

  /// Returns a stable lowercase identifier for metrics and structured logs.
  #[inline]
  #[must_use]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::InvalidRecipient => "invalid_recipient",
      Self::MailboxFull => "mailbox_full",
      Self::QuotaExceeded => "quota_exceeded",
      Self::SpamBlock => "spam_block",
      Self::IpReputation => "ip_reputation",
      Self::RdnsRejected => "rdns_rejected",
      Self::TlsError => "tls_error",
      Self::TooManyRecipients => "too_many_recipients",
      Self::RateLimited => "rate_limited",
      Self::DnsFailure => "dns_failure",
      Self::TransientOther => "transient_other",
      Self::PermanentOther => "permanent_other",
    }
  }
}

/// Recommended delivery & source action derived from [`BounceClass`] and status class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BounceAction {
  /// Transient failure suitable for scheduled retry with jittered backoff.
  Retryable,
  /// Transient batch-size rejection requiring recipient batch splitting.
  SplitRecipients,
  /// Source IP/host health failure warranting cooldown, retirement, or source switching.
  SwitchSource,
  /// Permanent non-recoverable bounce requiring failure marking and DSN emission.
  PermanentBounce,
}

impl BounceAction {
  /// Returns a stable lowercase identifier for metrics and structured logs.
  #[inline]
  #[must_use]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Retryable => "retryable",
      Self::SplitRecipients => "split_recipients",
      Self::SwitchSource => "switch_source",
      Self::PermanentBounce => "permanent_bounce",
    }
  }
}

/// Structured classification output produced by [`classify_bounce`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BounceVerdict {
  /// Parsed bounce category.
  pub class: BounceClass,
  /// Recommended queue/source action.
  pub action: BounceAction,
  /// Parsed RFC 3463 `(class, subject, detail)` tuple when present.
  pub enhanced: Option<(u8, u16, u16)>,
  /// Whether the failure is permanent (`5xx`, `5.y.z`, or inherently permanent bounce).
  pub permanent: bool,
  /// Whether receiver rate throttling / shaper tightening is warranted.
  pub throttle: bool,
}

impl BounceVerdict {
  /// Returns [`EnhancedCode`] when a valid RFC 3463 status tuple was parsed.
  #[inline]
  #[must_use]
  pub const fn enhanced_code(self) -> Option<EnhancedCode> {
    match self.enhanced {
      Some((class, subject, detail)) => EnhancedCode::new(class, subject, detail),
      None => None,
    }
  }
}

#[inline]
fn contains_ascii_ci(haystack: &[u8], needle_lower: &[u8]) -> bool {
  if needle_lower.is_empty() {
    return true;
  }
  haystack
    .windows(needle_lower.len())
    .any(|window| window.eq_ignore_ascii_case(needle_lower))
}

#[inline]
fn contains_any_ascii_ci(haystack: &[u8], needle_li: &[&str]) -> bool {
  needle_li
    .iter()
    .any(|needle| contains_ascii_ci(haystack, needle.as_bytes()))
}

#[inline]
const fn verdict(
  class: BounceClass,
  action: BounceAction,
  enhanced: Option<(u8, u16, u16)>,
  perm: bool,
  throttle: bool,
) -> BounceVerdict {
  BounceVerdict {
    class,
    action,
    enhanced,
    permanent: perm || matches!(action, BounceAction::PermanentBounce),
    throttle,
  }
}

/// Classifies an SMTP reply using RFC 3463 codes and provider diagnostic keywords.
#[must_use]
pub fn classify_bounce(
  smtp_code: Option<u16>,
  enhanced_code: Option<&str>,
  diagnostic: &str,
) -> BounceVerdict {
  let enhanced = enhanced_code
    .and_then(parse_enhanced_code)
    .or_else(|| parse_enhanced_code(diagnostic));
  let diag = diagnostic.as_bytes();
  let perm = is_permanent_status(smtp_code, enhanced);

  if contains_any_ascii_ci(
    diag,
    &[
      "reverse dns",
      "rdns",
      "ptr record",
      "cannot find your hostname",
      "client host rejected: cannot find",
      "4.7.25",
      "5.7.25",
      "helo command rejected",
    ],
  ) || matches!(enhanced, Some((_, 7, 25)))
  {
    return verdict(
      BounceClass::RdnsRejected,
      BounceAction::SwitchSource,
      enhanced,
      perm,
      false,
    );
  }

  if matches!(enhanced, Some((_, 5, 3))) || contains_any_ascii_ci(diag, &["too many recipients"]) {
    return verdict(
      BounceClass::TooManyRecipients,
      BounceAction::SplitRecipients,
      enhanced,
      perm,
      false,
    );
  }

  if contains_any_ascii_ci(
    diag,
    &[
      "spamhaus",
      "barracuda",
      "dnsbl",
      "rbl",
      "ip reputation",
      "poor reputation",
      "blocked using",
      "client host rejected",
      "ip rejected",
      "blacklist",
      "blocklist",
      "network is blocked",
    ],
  ) {
    return verdict(
      BounceClass::IpReputation,
      if perm {
        BounceAction::SwitchSource
      } else {
        BounceAction::Retryable
      },
      enhanced,
      perm,
      !perm,
    );
  }

  if contains_any_ascii_ci(
    diag,
    &[
      "rate limit",
      "too many connections",
      "too many messages",
      "throttl",
      "try again later",
      "greylist",
      "unsolicited rate",
      "4.7.28",
    ],
  ) || matches!(enhanced, Some((4, 7, 0 | 1 | 28)) | Some((4, 2, 1)))
  {
    return verdict(
      BounceClass::RateLimited,
      BounceAction::Retryable,
      enhanced,
      perm,
      true,
    );
  }

  if matches!(enhanced, Some((5, 1, 1..=10)))
    || contains_any_ascii_ci(
      diag,
      &[
        "user unknown",
        "no such user",
        "does not exist",
        "unknown user",
        "mailbox unavailable",
        "recipient address rejected",
        "recipient address is suppressed",
        "account has been disabled",
        "bad destination mailbox",
      ],
    )
  {
    return verdict(
      BounceClass::InvalidRecipient,
      BounceAction::PermanentBounce,
      enhanced,
      perm,
      false,
    );
  }

  if matches!(enhanced, Some((_, 2, 2)))
    || contains_any_ascii_ci(diag, &["mailbox full", "over quota", "quota exceeded"])
  {
    return verdict(
      BounceClass::MailboxFull,
      if perm {
        BounceAction::PermanentBounce
      } else {
        BounceAction::Retryable
      },
      enhanced,
      perm,
      false,
    );
  }

  if matches!(enhanced, Some((_, 2, 3)) | Some((_, 3, 4)))
    || contains_any_ascii_ci(
      diag,
      &["message too large", "size limit", "exceeds fixed maximum"],
    )
  {
    return verdict(
      BounceClass::QuotaExceeded,
      BounceAction::PermanentBounce,
      enhanced,
      perm,
      false,
    );
  }

  if matches!(enhanced, Some((_, 7, 5)))
    || contains_any_ascii_ci(diag, &["starttls", "tls required", "certificate"])
  {
    return verdict(
      BounceClass::TlsError,
      if perm {
        BounceAction::PermanentBounce
      } else {
        BounceAction::Retryable
      },
      enhanced,
      perm,
      false,
    );
  }

  if matches!(enhanced, Some((_, 4, 3 | 4)))
    || contains_any_ascii_ci(
      diag,
      &[
        "nxdomain",
        "no mx",
        "mx record",
        "host not found",
        "name service error",
      ],
    )
  {
    return verdict(
      BounceClass::DnsFailure,
      if perm {
        BounceAction::PermanentBounce
      } else {
        BounceAction::Retryable
      },
      enhanced,
      perm,
      false,
    );
  }

  if matches!(enhanced, Some((_, 7, 1 | 26)))
    || contains_any_ascii_ci(
      diag,
      &[
        "spam",
        "dmarc",
        "dkim",
        "spf",
        "unauthenticated",
        "policy rejection",
      ],
    )
  {
    return verdict(
      BounceClass::SpamBlock,
      if perm {
        BounceAction::PermanentBounce
      } else {
        BounceAction::Retryable
      },
      enhanced,
      perm,
      !perm,
    );
  }

  if perm {
    verdict(
      BounceClass::PermanentOther,
      BounceAction::PermanentBounce,
      enhanced,
      true,
      false,
    )
  } else {
    verdict(
      BounceClass::TransientOther,
      BounceAction::Retryable,
      enhanced,
      false,
      smtp_code == Some(421),
    )
  }
}
