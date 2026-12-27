# Dopasowywanie segmentów sieciowych dla adresów z podwójnym stosem

`CidrNet` umieszcza w tej samej rodzinie adresów do porównania adresy IPv4 mapowane na IPv6 oraz natywne adresy IPv4. Podczas tworzenia usuwane są bity hosta, a przy ponownych sprawdzaniach wystarczy znormalizować adresy i porównać maski. Zarówno parsowanie, jak i wyszukiwanie nie alokują pamięci.

## Sposób użycia

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Użyj `parse`, aby odczytać segment sieciowy z długością prefiksu, lub `new`, przekazując adres i długość prefiksu. Długość prefiksu mapowanego adresu po odjęciu 96 musi mieścić się w zakresie IPv4; w przeciwnym razie utworzenie obiektu się nie powiedzie. `network` i `prefix` zwracają znormalizowane wyniki.

`contains` najpierw normalizuje sprawdzany adres, a następnie porównuje go z segmentem sieciowym tej samej rodziny. Dlatego domyślny segment sieciowy dla natywnych adresów IPv6 również nie obejmuje adresów mapowanych. Pola protokołu, które wymagają zachowania oryginalnej rodziny adresów, należy zapisać oddzielnie.
