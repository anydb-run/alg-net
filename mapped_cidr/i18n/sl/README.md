# Ujemanje omrežnih segmentov z naslovi v dual-stack okolju

`CidrNet` v isti adresni družini primerja naslove IPv4, preslikane v IPv6, z izvornimi naslovi IPv4. Med konstruiranjem se izničijo gostiteljski bitovi, ponovna preverjanja pa zahtevajo le normalizacijo naslova in primerjavo maske. Razčlenjevanje in poizvedbe ne alokirata pomnilnika.

## Uporaba

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Z `parse` preberete omrežni segment s predponno dolžino, z `new` pa podate naslov in dolžino predpone. Dolžina predpone preslikanega naslova, zmanjšana za 96, mora biti znotraj območja IPv4, sicer konstrukcija ne uspe. Postopki `network` in `prefix` vrnejo normalizirano vrednost.

`contains` najprej normalizira preverjani naslov, nato pa ga primerja z omrežnim segmentom iste družine. Zato izvorni privzeti omrežni segment IPv6 ne vsebuje preslikanih naslovov. Polja protokola, ki morajo ohraniti izvorno adresno družino, je treba izvirno vrednost shraniti ločeno.
