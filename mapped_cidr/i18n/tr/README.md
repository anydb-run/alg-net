# Çift Yığın Adreslerde Ağ Aralığı Eşleşmesi

`CidrNet`, IPv6'ya eşlenmiş IPv4 adreslerini ve yerel IPv4 adreslerini aynı adres ailesi içinde karşılaştırır. Oluşturma sırasında ana bilgisayar biti temizlenir; tekrarlanan denetimlerde yalnızca adresin normalleştirilmesi ve maskenin karşılaştırılması yeterlidir. Ayrıştırma ve sorgulama sırasında bellek tahsis edilmez.

## Kullanım

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

`parse` ile önek uzunluğu belirtilmiş bir ağ aralığı okunabilir; `new` ile adres ve önek uzunluğu da aktarılabilir. Eşlenmiş adresin önek uzunluğundan 96 çıkarıldığında sonuç IPv4 aralığında kalmalıdır, aksi halde oluşturma başarısız olur. `network` ve `prefix` normalleştirilmiş sonuçları döndürür.

`contains`, sorgulanan adresi önce normalleştirir, ardından aynı aileden ağ aralığıyla karşılaştırır. Bu nedenle yerel IPv6 varsayılan ağ aralığı da eşlenmiş adresleri içermez. Orijinal adres ailesine ait protokol alanlarının korunması gerekiyorsa, orijinal değerler ayrı olarak saklanmalıdır.
