# Dual-stack aadresside võrgusegmendi sobitamine

`CidrNet` võrdleb IPv6-ks kaardistatud IPv4-aadresse ja kohalikke IPv4-aadresse ühes aadressiperekonnas. Konstrueerimisel kustutatakse hostibid; korduvate kontrollide korral piisab aadresside normaliseerimisest ja maskide võrdlemisest. Tõlgendamine ja päringud ei eralda mälu.

## Kasutamine

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Kasutage `parse`-i eesliitepikkusega võrgusegmendi lugemiseks või `new`-i, edastades aadressi ja eesliitepikkuse. Kaardistatud aadressi eesliitepikkus peab pärast 96 lahutamist jääma IPv4 vahemikku, muidu ebaõnnestub konstrueerimine. `network` ja `prefix` tagastavad normaliseeritud tulemused.

`contains` normaliseerib esmalt kontrollitava aadressi ja võrdleb seejärel sama aadressiperekonna võrgusegmenti. Seetõttu ei sisalda ka kohaliku IPv6 vaikimisi võrgusegment kaardistatud aadresse. Kui on vaja säilitada algset aadressiperekonda, tuleb vastavad protokoliväljad originaalväärtustena eraldi salvestada.
