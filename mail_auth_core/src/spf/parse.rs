//! Zero-regex RFC 7208 SPF record parser, CIDR matcher, and macro expander.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Qualifier {
  Pass,
  Fail,
  SoftFail,
  Neutral,
}

impl Qualifier {
  pub(crate) fn outcome(self) -> super::SpfOutcome {
    match self {
      Self::Pass => super::SpfOutcome::Pass,
      Self::Fail => super::SpfOutcome::Fail,
      Self::SoftFail => super::SpfOutcome::SoftFail,
      Self::Neutral => super::SpfOutcome::Neutral,
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Mechanism {
  All,
  Ip4 {
    addr: Ipv4Addr,
    prefix: u8,
  },
  Ip6 {
    addr: Ipv6Addr,
    prefix: u8,
  },
  A {
    domain: Option<String>,
    v4_prefix: u8,
    v6_prefix: u8,
  },
  Mx {
    domain: Option<String>,
    v4_prefix: u8,
    v6_prefix: u8,
  },
  Include(String),
  Exists(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Term {
  pub(crate) qual: Qualifier,
  pub(crate) mech: Mechanism,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SpfRecord {
  pub(crate) term_li: Vec<Term>,
  pub(crate) redirect: Option<String>,
}

/// Returns true if `txt` starts with the RFC 7208 `v=spf1` version prefix.
pub(crate) fn is_spf_txt(txt: &str) -> bool {
  if txt.eq_ignore_ascii_case("v=spf1") {
    return true;
  }
  txt.len() > 6
    && txt[..6].eq_ignore_ascii_case("v=spf1")
    && matches!(txt.as_bytes()[6], b' ' | b'\t')
}

/// Parses a single `v=spf1` record without regular expressions.
pub(crate) fn parse_spf_record(raw: &str) -> Result<SpfRecord> {
  let mut iter = raw.split_ascii_whitespace();
  let Some(ver) = iter.next() else {
    return Err(Error::SpfSyntax);
  };
  if !ver.eq_ignore_ascii_case("v=spf1") {
    return Err(Error::SpfSyntax);
  }

  let mut term_li = Vec::new();
  let mut redirect: Option<String> = None;

  for tok in iter {
    if let Some((mod_name, mod_val)) = tok.split_once('=') {
      if mod_name.eq_ignore_ascii_case("redirect") {
        if mod_val.is_empty() || redirect.is_some() {
          return Err(Error::SpfSyntax);
        }
        redirect = Some(mod_val.to_owned());
      }
      // `exp=` and unknown modifiers are ignored per RFC 7208 §6.
      continue;
    }

    let (qual, rest) = match tok.as_bytes().first() {
      Some(b'+') => (Qualifier::Pass, &tok[1..]),
      Some(b'-') => (Qualifier::Fail, &tok[1..]),
      Some(b'~') => (Qualifier::SoftFail, &tok[1..]),
      Some(b'?') => (Qualifier::Neutral, &tok[1..]),
      Some(_) => (Qualifier::Pass, tok),
      None => return Err(Error::SpfSyntax),
    };

    let mech = parse_mechanism(rest)?;
    term_li.push(Term { qual, mech });
  }

  Ok(SpfRecord { term_li, redirect })
}

fn parse_mechanism(raw: &str) -> Result<Mechanism> {
  if raw.eq_ignore_ascii_case("all") {
    return Ok(Mechanism::All);
  }

  if let Some((name, arg)) = raw.split_once(':') {
    if name.eq_ignore_ascii_case("ip4") {
      let (addr, prefix) = parse_ip4_cidr(arg)?;
      Ok(Mechanism::Ip4 { addr, prefix })
    } else if name.eq_ignore_ascii_case("ip6") {
      let (addr, prefix) = parse_ip6_cidr(arg)?;
      Ok(Mechanism::Ip6 { addr, prefix })
    } else if name.eq_ignore_ascii_case("a") {
      let (domain, v4_prefix, v6_prefix) = parse_domain_dual_cidr(arg)?;
      Ok(Mechanism::A {
        domain,
        v4_prefix,
        v6_prefix,
      })
    } else if name.eq_ignore_ascii_case("mx") {
      let (domain, v4_prefix, v6_prefix) = parse_domain_dual_cidr(arg)?;
      Ok(Mechanism::Mx {
        domain,
        v4_prefix,
        v6_prefix,
      })
    } else if name.eq_ignore_ascii_case("include") {
      if arg.is_empty() {
        return Err(Error::SpfSyntax);
      }
      Ok(Mechanism::Include(arg.to_owned()))
    } else if name.eq_ignore_ascii_case("exists") {
      if arg.is_empty() {
        return Err(Error::SpfSyntax);
      }
      Ok(Mechanism::Exists(arg.to_owned()))
    } else {
      Err(Error::SpfSyntax)
    }
  } else if raw.eq_ignore_ascii_case("a") {
    Ok(Mechanism::A {
      domain: None,
      v4_prefix: 32,
      v6_prefix: 128,
    })
  } else if raw.eq_ignore_ascii_case("mx") {
    Ok(Mechanism::Mx {
      domain: None,
      v4_prefix: 32,
      v6_prefix: 128,
    })
  } else if raw.len() > 2 && raw[..2].eq_ignore_ascii_case("a/") {
    let (v4_prefix, v6_prefix) = parse_dual_cidr(&raw[1..])?;
    Ok(Mechanism::A {
      domain: None,
      v4_prefix,
      v6_prefix,
    })
  } else if raw.len() > 3 && raw[..3].eq_ignore_ascii_case("mx/") {
    let (v4_prefix, v6_prefix) = parse_dual_cidr(&raw[2..])?;
    Ok(Mechanism::Mx {
      domain: None,
      v4_prefix,
      v6_prefix,
    })
  } else {
    Err(Error::SpfSyntax)
  }
}

fn parse_ip4_cidr(arg: &str) -> Result<(Ipv4Addr, u8)> {
  match arg.split_once('/') {
    Some((ip_str, len_str)) => {
      let addr = ip_str.parse::<Ipv4Addr>().map_err(|_| Error::SpfSyntax)?;
      let prefix = parse_prefix(len_str, 32)?;
      Ok((addr, prefix))
    }
    None => {
      let addr = arg.parse::<Ipv4Addr>().map_err(|_| Error::SpfSyntax)?;
      Ok((addr, 32))
    }
  }
}

fn parse_ip6_cidr(arg: &str) -> Result<(Ipv6Addr, u8)> {
  match arg.split_once('/') {
    Some((ip_str, len_str)) => {
      let addr = ip_str.parse::<Ipv6Addr>().map_err(|_| Error::SpfSyntax)?;
      let prefix = parse_prefix(len_str, 128)?;
      Ok((addr, prefix))
    }
    None => {
      let addr = arg.parse::<Ipv6Addr>().map_err(|_| Error::SpfSyntax)?;
      Ok((addr, 128))
    }
  }
}

fn parse_domain_dual_cidr(arg: &str) -> Result<(Option<String>, u8, u8)> {
  if arg.is_empty() {
    return Err(Error::SpfSyntax);
  }
  match arg.find('/') {
    Some(idx) => {
      let dom = &arg[..idx];
      let (v4, v6) = parse_dual_cidr(&arg[idx..])?;
      let domain = if dom.is_empty() {
        None
      } else {
        Some(dom.to_owned())
      };
      Ok((domain, v4, v6))
    }
    None => Ok((Some(arg.to_owned()), 32, 128)),
  }
}

/// Parses `/v4`, `//v6`, or `/v4//v6`.
fn parse_dual_cidr(cidr: &str) -> Result<(u8, u8)> {
  if let Some(rest) = cidr.strip_prefix("//") {
    let v6 = parse_prefix(rest, 128)?;
    Ok((32, v6))
  } else if let Some(rest) = cidr.strip_prefix('/') {
    match rest.split_once("//") {
      Some((v4_str, v6_str)) => {
        let v4 = parse_prefix(v4_str, 32)?;
        let v6 = parse_prefix(v6_str, 128)?;
        Ok((v4, v6))
      }
      None => {
        let v4 = parse_prefix(rest, 32)?;
        Ok((v4, 128))
      }
    }
  } else {
    Err(Error::SpfSyntax)
  }
}

fn parse_prefix(s: &str, max: u8) -> Result<u8> {
  if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
    return Err(Error::SpfSyntax);
  }
  let val = s.parse::<u8>().map_err(|_| Error::SpfSyntax)?;
  if val > max {
    return Err(Error::SpfSyntax);
  }
  Ok(val)
}

pub(crate) fn ip_match_v4(client: IpAddr, net: Ipv4Addr, prefix: u8) -> bool {
  let IpAddr::V4(ip) = client else {
    return false;
  };
  if prefix == 0 {
    return true;
  }
  let mask = u32::MAX << (32 - prefix);
  (u32::from(ip) & mask) == (u32::from(net) & mask)
}

pub(crate) fn ip_match_v6(client: IpAddr, net: Ipv6Addr, prefix: u8) -> bool {
  let IpAddr::V6(ip) = client else {
    return false;
  };
  if prefix == 0 {
    return true;
  }
  let mask = u128::MAX << (128 - prefix);
  (u128::from(ip) & mask) == (u128::from(net) & mask)
}

pub(crate) fn ip_match_addr(client: IpAddr, target: IpAddr, v4_prefix: u8, v6_prefix: u8) -> bool {
  match target {
    IpAddr::V4(net) => ip_match_v4(client, net, v4_prefix),
    IpAddr::V6(net) => ip_match_v6(client, net, v6_prefix),
  }
}

/// Lightweight zero-regex macro expansion for common RFC 7208 §7 tokens.
pub(crate) fn expand_macro(
  tpl: &str,
  domain: &str,
  ip: IpAddr,
  helo: &str,
  sender: &str,
) -> String {
  if !tpl.contains('%') {
    return tpl.to_owned();
  }
  let mut out = String::with_capacity(tpl.len());
  let mut chars = tpl.chars();
  while let Some(c) = chars.next() {
    if c != '%' {
      out.push(c);
      continue;
    }
    match chars.next() {
      Some('%') => out.push('%'),
      Some('_') => out.push(' '),
      Some('-') => out.push_str("%20"),
      Some('{') => {
        let mut spec = String::new();
        for m in chars.by_ref() {
          if m == '}' {
            break;
          }
          spec.push(m);
        }
        if let Some(code) = spec.chars().next() {
          match code.to_ascii_lowercase() {
            'd' => out.push_str(domain),
            'h' => out.push_str(helo),
            's' => out.push_str(sender),
            'l' => {
              let local = sender.split_once('@').map_or(sender, |(l, _)| l);
              out.push_str(local);
            }
            'o' => {
              let org = sender.split_once('@').map_or(domain, |(_, d)| d);
              out.push_str(org);
            }
            'i' => out.push_str(&ip.to_string()),
            'v' => match ip {
              IpAddr::V4(_) => out.push_str("in-addr"),
              IpAddr::V6(_) => out.push_str("ip6"),
            },
            _ => {}
          }
        }
      }
      Some(other) => {
        out.push('%');
        out.push(other);
      }
      None => out.push('%'),
    }
  }
  out
}
