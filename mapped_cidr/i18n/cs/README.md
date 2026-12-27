# Shoda sítí pro adresy s dvojitým zásobníkem

`CidrNet` umísťuje adresy IPv4 převedené na IPv6 i nativní adresy IPv4 do stejného adresního prostoru pro srovnání. Při konstrukci se smazou hostitelské bity; při opakovaných kontrolách stačí normalizovat adresu a porovnat masku. Vyhodnocení ani dotazy nealokují paměť.

## Použití

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Síť s délkou prefixu načtete pomocí `parse`, případně předáte adresu a délku prefixu pomocí `new`. Délka prefixu mapované adresy po odečtení 96 musí spadat do rozsahu IPv4, jinak konstrukce selže. `network` a `prefix` vracejí normalizovaný výsledek.

`contains` nejprve normalizuje ověřovanou adresu a poté ji porovná se sítí ve stejném adresním prostoru. Výchozí síť nativního IPv6 proto mapované adresy nezahrnuje. Pole protokolu, která mají zachovat původní adresní prostor, je třeba uložit zvlášť.
