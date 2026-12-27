# Nettssegmentmatching for dobbelstakksadressar

`CidrNet` legg IPv4-adressar som er mappa til IPv6 og opphavlege IPv4-adressar i same adressefamilie for å samanlikne dei. Ved konstruksjon vert vertsdelen nullstilt, og ved duplikatsjekk treng ein berre å normalisere adressa og samanlikne maska. Verken parsing eller oppslag allokerer minne.

## Bruk

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Bruk `parse` til å lese eit nettssegment med prefikslengd, eller bruk `new` med adresse og prefikslengd som parameterar. Prefikslengda til den mappa adressa minus 96 må liggje innanfor IPv4-området, elles mislykkast konstruksjonen. `network` og `prefix` returnerer normaliserte resultat.

`contains` normaliserer først adressa som skal kontrollerast, og samanliknar deretter med nettssegmentet i same adressefamilie. Difor omfattar heller ikkje standardnettet for opphavleg IPv6 mappa adressar. Protokollfelt som skal behalde den opphavlege adressefamilien, må lagre opphavsverdien separat.
