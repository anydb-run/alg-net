# Netwerksegmentmatching voor dual-stackadressen

`CidrNet` plaatst naar IPv6 gemapte IPv4-adressen en native IPv4-adressen in dezelfde adresfamilie voor vergelijking. Bij de constructie worden de hostbits gewist; bij herhaalde controles volstaat het normaliseren van het adres en het vergelijken van het masker. Zowel parsing als query's alloceren geen geheugen.

## Gebruik

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Gebruik `parse` om een netwerksegment met prefixlengte te lezen, of gebruik `new` om een adres en prefixlengte door te geven. De prefixlengte van een gemapt adres minus 96 moet binnen het IPv4-bereik vallen, anders mislukt de constructie. `network` en `prefix` retourneren het genormaliseerde resultaat.

`contains` normaliseert eerst het te controleren adres en vergelijkt vervolgens het netwerksegment binnen dezelfde adresfamilie. Daarom omvat een native IPv6-standaardsegment evenmin gemapte adressen. Voor protocolvelden die de oorspronkelijke adresfamilie moeten behouden, dient de oorspronkelijke waarde apart te worden opgeslagen.
