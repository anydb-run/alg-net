# Matchning av nätverkssegment för dual-stack-adresser

`CidrNet` jämför IPv4-adresser mappade till IPv6 med ursprungliga IPv4-adresser inom samma adressfamilj. Vid konstruktion rensas värdbitarna, och vid upprepade kontroller räcker det att normalisera adressen och jämföra masken. Varken analys eller sökning allokerar minne.

## Användning

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Använd `parse` för att läsa ett nätverkssegment med prefixlängd, eller `new` för att ange adress och prefixlängd. Prefixlängden för en mappad adress minus 96 måste ligga inom IPv4-området, annars misslyckas konstruktionen. `network` och `prefix` returnerar normaliserade resultat.

`contains` normaliserar först den adress som ska kontrolleras och jämför sedan med nätverkssegment inom samma familj. Därför inkluderar inte ens ursprungliga IPv6-standardsegment mappade adresser. Protokollfält som ska behålla den ursprungliga adressfamiljen bör spara originalvärdet separat.
