# Bi pilareko helbideen sare-tartearen parekatzea

`CidrNet`-ek IPv6ra mapatutako IPv4 helbideak eta jatorrizko IPv4 helbideak helbide-famila berean konparatzen ditu. Eraikuntzan ostalari-bitak garbitzen dira; berriztasun-egiaztaketan helbidea normalizatu eta maskara konparatzea besterik ez da behar. Ez da memoria esleitzen ez deskonposizioan ezta kontsultetan ere.

## Erabilera

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

`parse` erabiliz irakur daiteke aurrez-ahul-luzerarekin baterako sare-tarte bat; halaber, `new` bidez helbidea eta aurrez-ahul-luzera eman daitezke. Helbide mapatuaren aurrez-ahul-luzeratik 96 kentzean lortutako balioak IPv4ren tartean egon behar du; bestela eraikuntza huts egiten du. `network` eta `prefix` funtzioek emaitza normalizatuak itzultzen dituzte.

`contains` funtzioak lehenik kontsultatzeko helbidea normalizatzen du eta ondoren bere familiako sare-tartearekin konparatzen du. Horregatik jatorrizko IPv6ko sare-tarte lehenetsiek ere ez dute mapatutako helbiderik barne hartzen. Helbide-famila jatorriko protokolo-eremuak gorde behar badira, jatorrizko balioak beste nonbait gorde behar dira.
