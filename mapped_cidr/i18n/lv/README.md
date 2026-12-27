# Divu kaudžu adresu tīkla segmentu saskaņošana

`CidrNet` salīdzina uz IPv6 pārveidotas IPv4 adreses un vietējās IPv4 adreses vienā adreses saimē. Konstruēšanas laikā tiek dzēsti hosta biti, un atkārtotas pārbaudes laikā pietiek normalizēt adresi un salīdzināt masku. Gan parsēšana, gan vaicājumi neatvēl atmiņu.

## Lietošana

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Ar `parse` var nolasīt tīkla segmentu kopā ar prefiksa garumu, bet ar `new` — norādīt adresi un prefiksa garumu. Pārveidotas adreses prefiksa garums, atņemot 96, obligāti jāatrodas IPv4 diapazonā, citādi konstrukcija neizdosies. `network` un `prefix` atgriež normalizētu rezultātu.

`contains` vispirms normalizē pārbaudāmo adresi un pēc tam salīdzina tās pašas saimes tīkla segmentu. Tādēļ arī vietējā IPv6 noklusējuma tīkla segments neietver pārveidoto adresi. Protokola laukus, kas saglabā oriģinālo adreses saimi, vērtības jāglabā atsevišķi.
