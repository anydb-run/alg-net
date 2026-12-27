# A kettős verem-című hálózati tartományok illesztése

A `CidrNet` az IPv6-ra leképezett IPv4-címeket és a natív IPv4-címeket ugyanabban a címcsaládban hasonlítja össze. Az objektum létrehozásakor törli a gazdagép-biteket; ismételt ellenőrzéskor elegendő normalizálni a címet és összehasonlítani a maszkot. Sem a felbontás, sem a lekérdezés nem foglal memóriát.

## Használat

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

A `parse` függvénnyel előtaghosszal ellátott hálózati tartományt lehet olvasni, illetve a `new` függvénnyel címet és előtaghosszat is át lehet adni. A leképezett cím előtaghosszából levonva 96-ot az eredménynek az IPv4 tartományába kell esnie, ellenkező esetben a létrehozás sikertelen. A `network` és a `prefix` függvény normalizált eredményt ad vissza.

A `contains` először normalizálja a vizsgálandó címet, majd összehasonlítja az azonos címcsaládhoz tartozó hálózati tartománnyal. Emiatt a natív IPv6 alapértelmezett hálózati tartománya sem tartalmazza a leképezett címeket. Ha a protokoll mezői miatt meg kell őrizni az eredeti címcsaládot, az eredeti értéket külön el kell menteni.
