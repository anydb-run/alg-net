# Cyfatebiad parth rhwyd cyfeiriadau dwy stac

`CidrNet` yn cymharu cyfeiriadau IPv4 a mapir i IPv6 a chyfeiriadau IPv4 gwreiddiol o fewn yr un teulu cyfeiriadau. Wrth adeiladu, caiff y bitiau gwesteiwr eu clirio; wrth wirio droeon, dim ond normalaethu'r cyfeiriad a chymharu'r mask sydd ei angen. Nid yw naill ai dadansoddi na chwiliadu yn neilltuo cof.

## Defnydd

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Defnyddiwch `parse` i ddarllen parth rhwyd ag hyd rhagflas, neu ddefnyddiwch `new` i basio cyfeiriad a hyd y rhagflas. Rhaid i hyd y rhagflas ar gyfer cyfeiriad mapiedig, ar ôl tynnu 96 ohono, fod o fewn ystod IPv4; fel arall, bydd y adeiladu'n methu. Mae `network` a `prefix` yn dychwelyd canlyniadau wedi'u normalaethu.

`contains` yn normalaethu'r cyfeiriad dan archwilio yn gyntaf, yna'n cymharu â pharth rhwyd o'r un teulu. Felly, nid yw parth rhwyd rhagosodedig IPv6 gwreiddiol yn cynnwys cyfeiriadau mapiedig chwaith. Dylid cadw gwerthoedd gwreiddiol y meysydd protocol sy'n gofyn am gadw'r teulu cyfeiriadau gwreiddiol ar wahân.
