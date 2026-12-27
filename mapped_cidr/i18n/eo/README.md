# Kongruo de retsegmentoj per duobla-staka adresoj

`CidrNet` metas IPv4-adresojn mapitajn al IPv6 kaj nativajn IPv4-adresojn en la saman adresfamilion por komparo. Dum konstruado oni forigas la hostbitojn; dum ripeta kontrolado sufiĉas normaligi la adreson kaj kompari la maskon. Nek analizo nek serĉo asignas memoron.

## Uzo

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Uzu `parse` por legi retsegmenton kun prefiksa longo, aŭ `new` por transdoni adreson kaj prefikslongon. La prefiksa longo de mapita adreso minus 96 devas troviĝi en la intervalo de IPv4; alie la konstruado malsukcesas. `network` kaj `prefix` returnigas normaligitajn rezultojn.

`contains` unue normaligas la kontrolatan adreson kaj poste komparas ĝin kun retsegmento de la sama familio. Tial eĉ la defaŭlta retsegmento de nativa IPv6 ne enhavas mapitajn adresojn. Protokoloj, kiuj devas konservi la originan adresfamilion, devas aparte konservi la originalan valoron.
