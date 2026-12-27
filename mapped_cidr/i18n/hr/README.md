# Podudaranje mrežnih segmenata s adresama dvostrukog stoga

`CidrNet` upoređuje IPv4 adrese preslikane u IPv6 i izvorne IPv4 adrese u okviru iste adresne obitelji. Pri konstrukciji brišu se bitovi domaćina; pri provjeri ponavljanja dovoljno je normalizirati adresu i usporediti maske. Ni analiza ni upiti ne dodjeljuju memoriju.

## Upotreba

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Koristite `parse` za čitanje mrežnog segmenta s duljinom prefiksa ili `new` za proslijeđivanje adrese i duljine prefiksa. Duljina prefiksa preslikane adrese nakon oduzimanja 96 mora biti unutar raspona IPv4; u suprotnom konstrukcija ne uspijeva. `network` i `prefix` vraćaju normalizirane rezultate.

`contains` prvo normalizira adresu koju treba provjeriti, a zatim uspoređuje mrežne segmente iste obitelji. Zato ni zadani mrežni segment izvornog IPv6-a ne obuhvaća preslikane adrese. Polja protokola koja trebaju zadržati izvornu adresnu obitelj moraju zasebno spremiti izvorne vrijednosti.
