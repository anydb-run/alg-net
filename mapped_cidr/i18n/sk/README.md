# Porovnávanie sieťových segmentov dual-stack adries

`CidrNet` porovnáva IPv4 adresy mapované do IPv6 aj natívne IPv4 adresy v rámci rovnakej adresnej rodiny. Pri konštrukcii sa vymažú hostiteľské bity; pri opakovanej kontrole stačí normalizovať adresu a porovnať masku. Analýza aj vyhľadávanie nepridelujú pamäť.

## Použitie

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Na prečítanie sieťového segmentu s dĺžkou prefixu použite `parse`, prípadne cez `new` preložte adresu a dĺžku prefixu. Dĺžka prefixu mapovanej adresy po odčítaní 96 musí patriť do rozsahu IPv4, inak konštrukcia zlyhá. `network` aj `prefix` vrátia normalizované výsledky.

`contains` najprv normalizuje vyhľadávanú adresu a potom ju porovná so sieťovým segmentom rovnakej adresnej rodiny. Preto ani predvolený sieťový segment natívneho IPv6 neobsahuje mapované adresy. Polia protokolu, ktoré si majú zachovať pôvodnú adresnú rodinu, je potrebné uložiť samostatne s pôvodnou hodnotou.
