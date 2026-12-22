//! Zero-regex RFC 7489 DMARC policy parser and alignment evaluator (`verify` feature).

use ihash::{HashSet, HashSetExt};

use crate::error::{Error, Result};

/// DMARC identifier alignment mode (`adkim` / `aspf`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DmarcAlignMode {
  #[default]
  Relaxed,
  Strict,
}

/// DMARC policy disposition (`p` / `sp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DmarcPolicyAction {
  None,
  Quarantine,
  Reject,
}

/// Parsed `v=DMARC1` DNS TXT policy record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DmarcPolicy {
  pub policy: DmarcPolicyAction,
  pub subdomain_policy: Option<DmarcPolicyAction>,
  pub adkim: DmarcAlignMode,
  pub aspf: DmarcAlignMode,
  pub pct: u8,
  pub rua_li: Vec<String>,
  pub ruf_li: Vec<String>,
}

/// Alignment and disposition result produced by `DmarcPolicy::evaluate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DmarcResult {
  pub dkim_aligned: bool,
  pub spf_aligned: bool,
  pub pass: bool,
  pub disposition: DmarcPolicyAction,
}

impl DmarcPolicy {
  /// Parses a DMARC DNS TXT record (`v=DMARC1; p=...; ...`) without regular expressions.
  pub fn parse(raw: &str) -> Result<Self> {
    let mut seen_tag: HashSet<String> = HashSet::new();
    let mut policy: Option<DmarcPolicyAction> = None;
    let mut subdomain_policy: Option<DmarcPolicyAction> = None;
    let mut adkim = DmarcAlignMode::Relaxed;
    let mut aspf = DmarcAlignMode::Relaxed;
    let mut pct = 100u8;
    let mut rua_li = Vec::new();
    let mut ruf_li = Vec::new();

    let mut is_first = true;
    for part in raw.split(';') {
      let part = part.trim();
      if part.is_empty() {
        continue;
      }
      let (raw_name, raw_val) = part.split_once('=').ok_or(Error::DmarcSyntax)?;
      let name = raw_name.trim().to_ascii_lowercase();
      let val = raw_val.trim();

      if name.is_empty() || val.is_empty() {
        return Err(Error::DmarcSyntax);
      }

      if is_first {
        if name != "v" || val != "DMARC1" {
          return Err(Error::DmarcInvalidVersion);
        }
        is_first = false;
        seen_tag.insert(name);
        continue;
      }

      if !seen_tag.insert(name.clone()) {
        return Err(Error::DmarcDuplicateTag);
      }

      match name.as_str() {
        "v" => return Err(Error::DmarcDuplicateTag),
        "p" => policy = Some(parse_action(val)?),
        "sp" => subdomain_policy = Some(parse_action(val)?),
        "adkim" => adkim = parse_align_mode(val)?,
        "aspf" => aspf = parse_align_mode(val)?,
        "pct" => pct = parse_pct(val)?,
        "rua" => rua_li = parse_uri_li(val)?,
        "ruf" => ruf_li = parse_uri_li(val)?,
        // Unknown tags are ignored per RFC 7489 §6.3.
        _ => {}
      }
    }

    if is_first {
      return Err(Error::DmarcInvalidVersion);
    }

    Ok(Self {
      policy: policy.ok_or(Error::DmarcMissingTag)?,
      subdomain_policy,
      adkim,
      aspf,
      pct,
      rua_li,
      ruf_li,
    })
  }

  /// Evaluates DKIM and SPF alignment against `header_from` using a caller-supplied
  /// organizational domain extractor.
  pub fn evaluate(
    &self,
    header_from: &str,
    dkim_domain_li: &[&str],
    spf_domain: Option<&str>,
    is_subdomain: bool,
    org_domain_fn: impl Fn(&str) -> &str,
  ) -> DmarcResult {
    let dkim_aligned = dkim_domain_li
      .iter()
      .any(|d| check_domain_align(header_from, d, self.adkim, &org_domain_fn));
    let spf_aligned =
      spf_domain.is_some_and(|d| check_domain_align(header_from, d, self.aspf, &org_domain_fn));
    let pass = dkim_aligned || spf_aligned;

    let disposition = if pass {
      DmarcPolicyAction::None
    } else if is_subdomain {
      self.subdomain_policy.unwrap_or(self.policy)
    } else {
      self.policy
    };

    DmarcResult {
      dkim_aligned,
      spf_aligned,
      pass,
      disposition,
    }
  }

  /// Evaluates alignment using the built-in two-label `fallback_org_domain` extractor.
  pub fn evaluate_default(
    &self,
    header_from: &str,
    dkim_domain_li: &[&str],
    spf_domain: Option<&str>,
    is_subdomain: bool,
  ) -> DmarcResult {
    self.evaluate(
      header_from,
      dkim_domain_li,
      spf_domain,
      is_subdomain,
      fallback_org_domain,
    )
  }

  /// Returns whether a message falling in `bucket` (`0..100`) is subject to this policy's `pct`.
  pub const fn should_apply_pct(&self, bucket: u8) -> bool {
    bucket < self.pct
  }
}

/// Lightweight fallback organizational domain extractor returning the last two DNS labels.
pub fn fallback_org_domain(domain: &str) -> &str {
  let clean = domain.trim_end_matches('.');
  let mut dot_count = 0usize;
  for (idx, b) in clean.bytes().enumerate().rev() {
    if b == b'.' {
      dot_count += 1;
      if dot_count == 2 {
        return &clean[idx + 1..];
      }
    }
  }
  clean
}

/// Checks strict or relaxed organizational domain alignment between `header_from` and `auth_domain`.
pub fn check_domain_align(
  header_from: &str,
  auth_domain: &str,
  mode: DmarcAlignMode,
  org_domain_fn: impl Fn(&str) -> &str,
) -> bool {
  let from_clean = header_from.trim().trim_end_matches('.');
  let auth_clean = auth_domain.trim().trim_end_matches('.');
  if from_clean.is_empty() || auth_clean.is_empty() {
    return false;
  }
  match mode {
    DmarcAlignMode::Strict => from_clean.eq_ignore_ascii_case(auth_clean),
    DmarcAlignMode::Relaxed => {
      let from_org = org_domain_fn(from_clean).trim_end_matches('.');
      let auth_org = org_domain_fn(auth_clean).trim_end_matches('.');
      !from_org.is_empty() && from_org.eq_ignore_ascii_case(auth_org)
    }
  }
}

fn parse_action(val: &str) -> Result<DmarcPolicyAction> {
  if val.eq_ignore_ascii_case("none") {
    Ok(DmarcPolicyAction::None)
  } else if val.eq_ignore_ascii_case("quarantine") {
    Ok(DmarcPolicyAction::Quarantine)
  } else if val.eq_ignore_ascii_case("reject") {
    Ok(DmarcPolicyAction::Reject)
  } else {
    Err(Error::DmarcInvalidValue)
  }
}

fn parse_align_mode(val: &str) -> Result<DmarcAlignMode> {
  if val.eq_ignore_ascii_case("r") {
    Ok(DmarcAlignMode::Relaxed)
  } else if val.eq_ignore_ascii_case("s") {
    Ok(DmarcAlignMode::Strict)
  } else {
    Err(Error::DmarcInvalidValue)
  }
}

fn parse_pct(val: &str) -> Result<u8> {
  if !val.bytes().all(|b| b.is_ascii_digit()) {
    return Err(Error::DmarcInvalidValue);
  }
  let pct = val.parse::<u8>().map_err(|_| Error::DmarcInvalidValue)?;
  if pct > 100 {
    return Err(Error::DmarcInvalidValue);
  }
  Ok(pct)
}

fn parse_uri_li(val: &str) -> Result<Vec<String>> {
  let mut out = Vec::new();
  for item in val.split(',') {
    let uri = item.trim();
    if uri.is_empty() {
      return Err(Error::DmarcInvalidValue);
    }
    out.push(uri.to_owned());
  }
  Ok(out)
}
