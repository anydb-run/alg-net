# Përputhja e segmentit të rrjetit për adresat me dy grumbuj

`CidrNet` i vendos në të njëjtën familje adresash për krahasim adresat IPv4 të hartuara në IPv6 dhe adresat origjinale IPv4. Gjatë ndërtimit hiqen bitët e hostit; gjatë kontrollit të përsëritur mjafton të normalizohen adresat dhe të krahasohen maskat. As analizimi, as kërkimi nuk alokojnë memorie.

## Përdorimi

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Përdorni `parse` për të lexuar një segment rrjeti me gjatësinë e prefiksit, ose `new` për të kaluar adresën dhe gjatësinë e prefiksit. Pas zbritjes së 96 nga gjatësia e prefiksit të adresës së hartuar, rezultati duhet të jetë brenda intervalit IPv4; përndryshe, ndërtimi dështon. `network` dhe `prefix` kthejnë rezultatin e normalizuar.

`contains` normalizon fillimisht adresën që duhet kontrolluar dhe më pas e krahason me segmentin e rrjetit të së njëjtës familje. Prandaj, as segmenti parazgjedhor i IPv6-së origjinale nuk përmban adresat e hartuara. Fushat e protokollit që duhet të ruajnë familjen origjinale të adresave duhet t'i ruajnë vlerat e tyre fillestare veçmas.
