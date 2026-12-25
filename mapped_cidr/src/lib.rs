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

  /// Builds a normalized IPv4 network, rejecting `prefix > 32`.
  #[inline]
  pub const fn v4(network: Ipv4Addr, prefix: u8) -> Option<Self> {
    if prefix > 32 {
      return None;
    }
    let masked = Ipv4Addr::from_bits(network.to_bits() & v4_mask(prefix));
    Some(Self {
      network: IpAddr::V4(masked),
      prefix,
    })
  }

  /// Builds a normalized IPv6 network, folding IPv4-mapped addresses (`::ffff:0:0/96`) to IPv4.
  #[inline]
  pub const fn v6(network: Ipv6Addr, prefix: u8) -> Option<Self> {
    let bits = network.to_bits();
    if (bits >> 32) == 0xffff {
      if prefix < 96 {
        return None;
      }
      return Self::v4(Ipv4Addr::from_bits(bits as u32), prefix - 96);
    }
    if prefix > 128 {
      return None;
    }
    let masked = Ipv6Addr::from_bits(bits & v6_mask(prefix));
    Some(Self {
      network: IpAddr::V6(masked),
      prefix,
    })
  }

  /// Builds a network, rejecting an out-of-range prefix.
  #[inline]
  pub const fn new(network: IpAddr, prefix: u8) -> Option<Self> {
    match network {
      IpAddr::V4(v4) => Self::v4(v4, prefix),
      IpAddr::V6(v6) => Self::v6(v6, prefix),
    }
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
const fn v4_mask(prefix: u8) -> u32 {
  if prefix == 0 {
    0
  } else {
    u32::MAX << (32 - prefix)
  }
}

/// Mask of one IPv6 prefix length.
#[inline]
const fn v6_mask(prefix: u8) -> u128 {
  if prefix == 0 {
    0
  } else {
    u128::MAX << (128 - prefix)
  }
}
