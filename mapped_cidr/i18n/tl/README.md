# Pagtutugma ng Network Segment para sa Mga Dual-Stack na Address

`CidrNet` ay naglalarang parehong address family para sa mga IPv4 address na na-mapping sa IPv6 at mga native IPv4 address. Sa pagbuo, tinutanggal ang mga host bit; sa paulit-ulit na pag-check, sapat na lang ang pag-normalize ng address at paghahambing ng mask. Ang pag-parse at pag-query ay hindi naglalaan ng memorya.

## Paggamit

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Gamitin ang `parse` para basahin ang network segment na may prefix length, o gamitin ang `new` at ilipat ang address at prefix length. Ang prefix length ng na-mapped na address na binawasan ng 96 ay dapat nasa loob ng saklaw ng IPv4; kung hindi, mabibigo ang pagbuo. Ang `network` at `prefix` ay nagbabalik ng normalized na resulta.

Una munang ini-normalize ng `contains` ang address na susuriin, pagkatapos ay ikinukumpara ito sa network segment na nasa parehong address family. Dahil dito, ang default na network segment ng native IPv6 ay hindi rin kasama ang mga na-mapped na address. Ang mga protocol field na kailangang mapanatili ang orihinal na address family ay dapat i-imbak nang hiwalay ang original na value.
