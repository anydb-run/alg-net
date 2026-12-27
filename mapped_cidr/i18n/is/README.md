# Samsvörun netkappa fyrir tvístaða netfang

`CidrNet` ber saman IPv4-netfang sem vörpuð hafa verið yfir í IPv6 og upprunaleg IPv4-netfang innan sama netfangsflokks. Við smíði eru hlaðbústaðbitarnir fjarlægðir, og við endurtefna athugun nægir að staðla netfangin og bera maskuna saman. Hvorki greining né fyrirspurn úthlutar minni.

## Notkun

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Með `parse` má lesa netkappa með forskeytisstærð, eða nota `new` og færa inn netfang og forskeytisstærð. Forskeytisstærð vörpuðs netfangs mínus 96 verður að falla innan IPv4-bilsins, annars mistekst smíðin. `network` og `prefix` skila staðlaðri niðurstöðu.

`contains` staðlar fyrst netfangið sem á að athuga og ber þá saman við netkappa í sama flokki. Því inniheldur sjálfgefinn netkappa upprunalegs IPv6 ekki vörpuð netfang. Fyrir samskiptareglur sem þurfa að varðveita upprunalegan netfangsflokk er nauðsynlegt að vista upprunalegu gildin sérstaklega.
