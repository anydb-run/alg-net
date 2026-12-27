# Coincidència de subxarxes per a adreces de doble pila

`CidrNet` compara en la mateixa família d'adreces les adreces IPv4 mapejades a IPv6 i les adreces IPv4 natives. En construir-lo, esborra els bits d'amfitrió; en verificar duplicats, només cal normalitzar les adreces i comparar les màscares. Ni l'anàlisi ni les consultes reserven memòria.

## Ús

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Utilitzeu `parse` per llegir una subxarxa amb la seva longitud de prefix, o bé `new` passant-hi una adreça i la longitud del prefix. La longitud del prefix de l'adreça mapejada menys 96 ha de quedar dins del rang IPv4; altrament, la construcció fallarà. `network` i `prefix` retornen resultats normalitzats.

`contains` normalitza primer l'adreça a comprovar i després la compara amb subxarxes de la mateixa família. Per tant, les subxarxes per defecte de IPv6 natu tampoc no inclouen adreces mapejades. Els camps de protocol que necessitin conservar la família d'adreces original han de guardar-ne el valor original per separat.
