use smtp_bounce::{
  BounceAction, BounceClass, BounceVerdict, EnhancedCode, classify_bounce, parse_enhanced_code,
};

#[test]
fn enhanced_code_parsing_and_boundaries() {
  assert_eq!(
    parse_enhanced_code("550 5.7.25 Client host rejected"),
    Some((5, 7, 25))
  );
  assert_eq!(
    parse_enhanced_code("550-5.1.1 User unknown."),
    Some((5, 1, 1))
  );
  assert_eq!(parse_enhanced_code("smtp;4.2.1"), Some((4, 2, 1)));
  assert_eq!(parse_enhanced_code("250 2.0.0 OK"), Some((2, 0, 0)));
  assert_eq!(parse_enhanced_code("status=[4.7.28]"), Some((4, 7, 28)));
  assert_eq!(parse_enhanced_code("550 (5.3.4) too big"), Some((5, 3, 4)));
  assert_eq!(parse_enhanced_code("5.999.999"), Some((5, 999, 999)));

  // Reject invalid classes, IPv4 addresses, over-long fields, signs, and incomplete codes.
  assert_eq!(parse_enhanced_code("no enhanced code here"), None);
  assert_eq!(parse_enhanced_code("192.0.2.1"), None);
  assert_eq!(parse_enhanced_code("5.1.1.2"), None);
  assert_eq!(parse_enhanced_code("3.1.1"), None);
  assert_eq!(parse_enhanced_code("6.0.0"), None);
  assert_eq!(parse_enhanced_code("5.1.1000"), None);
  assert_eq!(parse_enhanced_code("5.1000.1"), None);
  assert_eq!(parse_enhanced_code("5..1"), None);
  assert_eq!(parse_enhanced_code("5.1."), None);
  assert_eq!(parse_enhanced_code("5.+1.1"), None);
  assert_eq!(parse_enhanced_code("v5.1.1"), None);

  let Some(parsed) = EnhancedCode::parse("452 4.5.3") else {
    panic!("expected valid enhanced code");
  };
  assert_eq!(
    parsed,
    EnhancedCode {
      class: 4,
      subject: 5,
      detail: 3,
    }
  );
  assert!(parsed.is_transient());
  assert!(!parsed.is_permanent());
  assert!(!parsed.is_success());
  assert_eq!(parsed.as_tuple(), (4, 5, 3));
  assert_eq!(<(u8, u16, u16)>::from(parsed), (4, 5, 3));
  assert_eq!(parsed.to_string(), "4.5.3");

  assert_eq!(
    EnhancedCode::new(2, 0, 0).map(|c| c.is_success()),
    Some(true)
  );
  assert_eq!(
    EnhancedCode::new(5, 1, 1).map(|c| c.is_permanent()),
    Some(true)
  );
  assert_eq!(EnhancedCode::new(1, 0, 0), None);
  assert_eq!(EnhancedCode::new(5, 1000, 0), None);
  assert_eq!(EnhancedCode::new(5, 0, 1000), None);
}

#[test]
fn classify_all_twelve_bounce_classes() {
  let mut seen = [false; 12];
  let mut record = |v: BounceVerdict| {
    if let Some(idx) = BounceClass::ALL.iter().position(|item| *item == v.class) {
      seen[idx] = true;
    }
    v
  };

  // 1. InvalidRecipient
  let v1 = record(classify_bounce(
    Some(550),
    None,
    "5.1.1 The email account does not exist",
  ));
  assert_eq!(v1.class, BounceClass::InvalidRecipient);
  assert_eq!(v1.action, BounceAction::PermanentBounce);
  assert_eq!(v1.enhanced, Some((5, 1, 1)));
  assert!(v1.permanent);
  assert!(!v1.throttle);
  assert_eq!(
    v1.enhanced_code(),
    Some(EnhancedCode {
      class: 5,
      subject: 1,
      detail: 1,
    })
  );

  // 2. MailboxFull (permanent & transient)
  let v2 = record(classify_bounce(
    Some(552),
    None,
    "5.2.2 Over quota mailbox full",
  ));
  assert_eq!(v2.class, BounceClass::MailboxFull);
  assert_eq!(v2.action, BounceAction::PermanentBounce);
  assert!(v2.permanent);

  let v2_temp = classify_bounce(Some(452), None, "4.2.2 Quota exceeded");
  assert_eq!(v2_temp.class, BounceClass::MailboxFull);
  assert_eq!(v2_temp.action, BounceAction::Retryable);
  assert!(!v2_temp.permanent);

  // 3. QuotaExceeded
  let v3 = record(classify_bounce(
    Some(552),
    None,
    "5.3.4 Message exceeds fixed maximum message size",
  ));
  assert_eq!(v3.class, BounceClass::QuotaExceeded);
  assert_eq!(v3.action, BounceAction::PermanentBounce);
  assert!(v3.permanent);

  // 4. SpamBlock (permanent & transient)
  let v4 = record(classify_bounce(
    Some(550),
    None,
    "5.7.26 Unauthenticated email rejected by DMARC policy",
  ));
  assert_eq!(v4.class, BounceClass::SpamBlock);
  assert_eq!(v4.action, BounceAction::PermanentBounce);
  assert!(v4.permanent);
  assert!(!v4.throttle);

  let v4_temp = classify_bounce(Some(451), None, "4.7.26 Temporary SPF policy failure");
  assert_eq!(v4_temp.class, BounceClass::SpamBlock);
  assert_eq!(v4_temp.action, BounceAction::Retryable);
  assert!(!v4_temp.permanent);
  assert!(v4_temp.throttle);

  // 5. IpReputation (permanent & transient)
  let v5 = record(classify_bounce(
    Some(554),
    None,
    "5.7.1 blocked by DNSBL policy",
  ));
  assert_eq!(v5.class, BounceClass::IpReputation);
  assert_eq!(v5.action, BounceAction::SwitchSource);
  assert!(v5.permanent);
  assert!(!v5.throttle);

  let v5_temp = classify_bounce(Some(421), None, "4.7.1 Listed in Spamhaus RBL");
  assert_eq!(v5_temp.class, BounceClass::IpReputation);
  assert_eq!(v5_temp.action, BounceAction::Retryable);
  assert!(!v5_temp.permanent);
  assert!(v5_temp.throttle);

  // 6. RdnsRejected (transient & permanent)
  let v6 = record(classify_bounce(
    Some(421),
    Some("4.7.25"),
    "Client host rejected: cannot find your reverse hostname PTR",
  ));
  assert_eq!(v6.class, BounceClass::RdnsRejected);
  assert_eq!(v6.action, BounceAction::SwitchSource);
  assert_eq!(v6.enhanced, Some((4, 7, 25)));
  assert!(!v6.permanent);
  assert!(!v6.throttle);

  // 7. TlsError
  let v7 = record(classify_bounce(
    Some(451),
    None,
    "TLS handshake failed STARTTLS required",
  ));
  assert_eq!(v7.class, BounceClass::TlsError);
  assert_eq!(v7.action, BounceAction::Retryable);
  assert!(!v7.permanent);

  // 8. TooManyRecipients
  let v8 = record(classify_bounce(
    Some(452),
    None,
    "4.5.3 Too many recipients",
  ));
  assert_eq!(v8.class, BounceClass::TooManyRecipients);
  assert_eq!(v8.action, BounceAction::SplitRecipients);
  assert!(!v8.permanent);

  // 9. RateLimited
  let v9 = record(classify_bounce(
    Some(421),
    None,
    "4.7.0 Our system detected unusual rate",
  ));
  assert_eq!(v9.class, BounceClass::RateLimited);
  assert_eq!(v9.action, BounceAction::Retryable);
  assert!(v9.throttle);
  assert!(!v9.permanent);

  // 10. DnsFailure
  let v10 = record(classify_bounce(
    Some(450),
    None,
    "Host or domain name not found NXDOMAIN",
  ));
  assert_eq!(v10.class, BounceClass::DnsFailure);
  assert_eq!(v10.action, BounceAction::Retryable);
  assert!(!v10.permanent);

  // 11. TransientOther (421 throttle vs 451 non-throttle)
  let v11 = record(classify_bounce(Some(421), None, "Service closing channel"));
  assert_eq!(v11.class, BounceClass::TransientOther);
  assert_eq!(v11.action, BounceAction::Retryable);
  assert!(v11.throttle);
  assert!(!v11.permanent);

  let v11_no_throttle = classify_bounce(Some(451), None, "4.3.0 Local error in processing");
  assert_eq!(v11_no_throttle.class, BounceClass::TransientOther);
  assert_eq!(v11_no_throttle.action, BounceAction::Retryable);
  assert!(!v11_no_throttle.throttle);

  // 12. PermanentOther
  let v12 = record(classify_bounce(Some(554), None, "5.6.0 Transaction failed"));
  assert_eq!(v12.class, BounceClass::PermanentOther);
  assert_eq!(v12.action, BounceAction::PermanentBounce);
  assert!(v12.permanent);
  assert!(!v12.throttle);

  assert!(seen.iter().all(|flag| *flag));
}

#[test]
fn precedence_utf8_and_status_edge_cases() {
  // RdnsRejected takes precedence over IpReputation even when "client host rejected" appears.
  let rdns = classify_bounce(
    Some(550),
    None,
    "550 5.7.25 Client host rejected: cannot find your hostname",
  );
  assert_eq!(rdns.class, BounceClass::RdnsRejected);
  assert_eq!(rdns.action, BounceAction::SwitchSource);
  assert!(rdns.permanent);

  // RateLimited takes precedence over SpamBlock on 4.7.1 greylisting.
  let greylist = classify_bounce(Some(451), Some("4.7.1"), "Greylisted, try again later");
  assert_eq!(greylist.class, BounceClass::RateLimited);
  assert!(greylist.throttle);

  // Explicit SMTP status code overrides enhanced class for permanence, while None falls back to enhanced.
  let enhanced_perm = classify_bounce(None, Some("5.4.4"), "Unable to route");
  assert_eq!(enhanced_perm.class, BounceClass::DnsFailure);
  assert_eq!(enhanced_perm.action, BounceAction::PermanentBounce);
  assert!(enhanced_perm.permanent);

  let smtp_overrides = classify_bounce(Some(450), Some("5.4.4"), "Temporary routing glitch");
  assert_eq!(smtp_overrides.class, BounceClass::DnsFailure);
  assert_eq!(smtp_overrides.action, BounceAction::Retryable);
  assert!(!smtp_overrides.permanent);

  // UTF-8 diagnostics mixed with ASCII keywords must match case-insensitively without allocation.
  let utf8 = classify_bounce(None, None, "投递失败: USER UNKNOWN (账户不存在)");
  assert_eq!(utf8.class, BounceClass::InvalidRecipient);
  assert_eq!(utf8.action, BounceAction::PermanentBounce);
  assert!(utf8.permanent);

  // Invalid explicit enhanced_code falls back to diagnostic parsing.
  let fallback_diag = classify_bounce(Some(553), Some("invalid"), "5.5.3 Too many recipients");
  assert_eq!(fallback_diag.class, BounceClass::TooManyRecipients);
  assert_eq!(fallback_diag.enhanced, Some((5, 5, 3)));
  assert_eq!(fallback_diag.action, BounceAction::SplitRecipients);
  assert!(fallback_diag.permanent);

  // Stable string identifiers are non-empty.
  for class in BounceClass::ALL {
    assert!(!class.as_str().is_empty());
  }
  for action in [
    BounceAction::Retryable,
    BounceAction::SplitRecipients,
    BounceAction::SwitchSource,
    BounceAction::PermanentBounce,
  ] {
    assert!(!action.as_str().is_empty());
  }
}
