# Matchning af netværkssegmenter for dobbeltstak-adresser

`CidrNet` sammenligner IPv4-adresser, der er kortlagt til IPv6, med oprindelige IPv4-adresser inden for samme adressefamilie. Ved konstruktion fjernes værtbitterne, og ved gentagne kontroller skal adressen normaliseres og masken sammenlignes. Hverken fortolkning eller forespørgsler allokerer hukommelse.

## Brug

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Brug `parse` til at læse et netværkssegment med præfikslængde, eller brug `new` til at angive adresse og præfikslængde. Præfikslængden for den kortlagte adresse minus 96 skal ligge inden for IPv4-området; ellers mislykkes konstruktionen. `network` og `prefix` returnerer normaliserede resultater.

`contains` normaliserer først den adresse, der skal kontrolleres, og sammenligner derefter netværkssegmenter inden for samme familie. Derfor omfatter det standardnetværkssegment for oprindelig IPv6 heller ikke kortlagte adresser. Protokolfelter, der skal bevare den oprindelige adressefamilie, skal gemme originalværdierne separat.
