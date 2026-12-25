use mapped_cidr::CidrNet;

#[test]
fn cidr_matches_and_normalizes_ipv4_mapped_ipv6() {
  let net = CidrNet::parse("10.0.0.0/8").expect("cidr");
  assert_eq!(net.prefix(), 8);
  assert!(net.contains("10.1.2.3".parse().expect("ip")));
  assert!(!net.contains("11.1.2.3".parse().expect("ip")));

  let mapped = CidrNet::parse("::ffff:10.0.0.0/104").expect("mapped cidr");
  assert_eq!(mapped.prefix(), 8);
  assert!(mapped.contains("10.9.8.7".parse().expect("ip")));
  assert!(mapped.contains("::ffff:10.9.8.7".parse().expect("mapped ip")));

  let v6 = CidrNet::parse("2001:db8::/32").expect("v6 cidr");
  assert!(v6.contains("2001:db8::1".parse().expect("v6 ip")));
  assert!(!v6.contains("2001:db9::1".parse().expect("v6 ip")));
  assert!(CidrNet::parse("10.0.0.0/33").is_none());
  assert!(CidrNet::parse("::ffff:10.0.0.0/95").is_none());
}

#[test]
fn canonical_family_and_boundary() {
  for prefix in 0..=32 {
    let v4 = CidrNet::new("192.0.2.129".parse().unwrap(), prefix).unwrap();
    let mapped = CidrNet::new("::ffff:192.0.2.129".parse().unwrap(), prefix + 96).unwrap();
    assert_eq!(mapped, v4);
    assert!(mapped.contains("::ffff:192.0.2.129".parse().unwrap()));
    assert!(!v4.contains("::1".parse().unwrap()));
  }
  let v6 = CidrNet::parse("::/0").unwrap();
  assert!(v6.contains("::1".parse().unwrap()));
  assert!(!v6.contains("::ffff:192.0.2.1".parse().unwrap()));
  assert_eq!(
    CidrNet::parse("127.0.0.1/0").unwrap().network().to_string(),
    "0.0.0.0"
  );
  assert!(CidrNet::parse("::/129").is_none());
}

#[test]
fn const_constructors_build_static_dual_stack_table() {
  use core::net::{IpAddr, Ipv4Addr, Ipv6Addr};

  const DOC_NETS: [CidrNet; 4] = [
    CidrNet::v4(Ipv4Addr::new(198, 51, 100, 99), 24).expect("RFC 5737 TEST-NET-2"),
    CidrNet::v4(Ipv4Addr::new(203, 0, 113, 42), 24).expect("RFC 5737 TEST-NET-3"),
    CidrNet::v6(Ipv6Addr::new(0x0064, 0xff9b, 0, 0, 0, 0, 0, 0), 96).expect("NAT64 well-known"),
    CidrNet::new(IpAddr::V6(Ipv6Addr::new(0x2001, 0, 0, 0, 0, 0, 0, 1)), 32).expect("Teredo"),
  ];
  const MAPPED_V4: CidrNet =
    CidrNet::v6(Ipv6Addr::new(0, 0, 0, 0, 0, 0xffff, 0x0a00, 0x0001), 104).expect("mapped v4");

  assert_eq!(
    DOC_NETS[0].network(),
    IpAddr::V4(Ipv4Addr::new(198, 51, 100, 0))
  );
  assert!(DOC_NETS[0].contains("198.51.100.1".parse().expect("ip")));
  assert!(DOC_NETS[1].contains("203.0.113.254".parse().expect("ip")));
  assert!(DOC_NETS[2].contains("64:ff9b::169.254.169.254".parse().expect("ip")));
  assert!(DOC_NETS[3].contains("2001::1".parse().expect("ip")));
  assert_eq!(
    MAPPED_V4,
    CidrNet::v4(Ipv4Addr::new(10, 0, 0, 0), 8).expect("v4")
  );
  assert!(CidrNet::v4(Ipv4Addr::LOCALHOST, 33).is_none());
  assert!(CidrNet::v6(Ipv6Addr::LOCALHOST, 129).is_none());
  assert!(CidrNet::v6(Ipv6Addr::new(0, 0, 0, 0, 0, 0xffff, 0x0a00, 0x0001), 95).is_none());
}
