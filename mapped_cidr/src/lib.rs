//! Canonical network membership for dual-stack applications.
#![no_std]
#![forbid(unsafe_code)]

use core::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// One pre-parsed IPv4 or IPv6 network.
///
/// An IPv4-mapped IPv6 address is normalized to IPv4, including the 96-bit
/// prefix adjustment, so `::ffff:10.0.0.1` matches `10.0.0.0/8` instead of
/// silently living in a different family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CidrNet {
  network: IpAddr,
  prefix: u8,
}

impl CidrNet {
  /// Parses `address/prefix`, normalizing IPv4-mapped IPv6 networks.
  pub fn parse(text: &str) -> Option<Self> {
    let (network, prefix) = text.split_once('/')?;
    let network: IpAddr = network.parse().ok()?;
    let prefix: u8 = prefix.parse().ok()?;
    Self::new(network, prefix)
  }

  /// Builds a network, rejecting an out-of-range prefix.
  pub fn new(network: IpAddr, prefix: u8) -> Option<Self> {
    if let IpAddr::V6(v6) = network
      && let Some(v4) = v6.to_ipv4_mapped()
    {
      if prefix < 96 {
        return None;
      }
      return Self::new(IpAddr::V4(v4), prefix - 96);
    }
    let network = match network {
      IpAddr::V4(v4) if prefix <= 32 => IpAddr::V4(Ipv4Addr::from(u32::from(v4) & v4_mask(prefix))),
      IpAddr::V6(v6) if prefix <= 128 => {
        IpAddr::V6(Ipv6Addr::from(u128::from(v6) & v6_mask(prefix)))
      }
      _ => return None,
    };
    Some(Self { network, prefix })
  }

  /// Network address with the host bits cleared.
  #[inline]
  pub const fn network(self) -> IpAddr {
    self.network
  }

  /// Prefix length in the normalized address family.
  #[inline]
  pub const fn prefix(self) -> u8 {
    self.prefix
  }

  /// Whether `host` lies inside this network.
  #[inline]
  pub fn contains(self, host: IpAddr) -> bool {
    let host = host.to_canonical();
    match (self.network, host) {
      (IpAddr::V4(network), IpAddr::V4(host)) => {
        let mask = v4_mask(self.prefix);
        u32::from(network) == u32::from(host) & mask
      }
      (IpAddr::V6(network), IpAddr::V6(host)) => {
        let mask = v6_mask(self.prefix);
        u128::from(network) == u128::from(host) & mask
      }
      _ => false,
    }
  }
}

/// Mask of one IPv4 prefix length.
#[inline]
fn v4_mask(prefix: u8) -> u32 {
  if prefix == 0 {
    0
  } else {
    u32::MAX << (32 - prefix)
  }
}

/// Mask of one IPv6 prefix length.
#[inline]
fn v6_mask(prefix: u8) -> u128 {
  if prefix == 0 {
    0
  } else {
    u128::MAX << (128 - prefix)
  }
}
