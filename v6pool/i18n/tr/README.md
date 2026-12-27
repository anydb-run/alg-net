# IPv6 /64 önek havuzu ve statesiz ters alan adı kodlama/kod çözme

`v6pool`, IPv6 `/64` önek değer türü, korunmuş arayüz tanımlayıcılarından kaçınma ve deterministik türetme, `ip6.arpa.` için sıfır tahsisli çift yönlü kodlama/kod çözme ile statesiz ileri onaylı ters DNS ana makine adı kodlama/kod çözme işlevleri sunar.

Varsayılan olarak `std` kapalıyken bile `no_std` artı `alloc` ortamlarında kullanılabilir. Temel kodlama/kod çözme, düzenli ifadeler veya serileştirme çerçevelerine bağlı değildir; karma işlemleri için tek tip olarak [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) kullanılır.

## Kullanım

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Adresten /64 öneki oluştur ve ana makine bitlerini sıfırla.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("geçerli IPv6 adresi"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("geçerli ağ segmenti")
  );

  // Korunmayan bir arayüz tanımlayıcısını deterministik olarak türet.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Yığın tamponunda ip6.arpa. çift yönlü kodlama/kod çözme gerçekleştir.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Statesiz ileri ve ters ana makine adı arasında çift yönlü geçiş yap.
  let fqdn = encode_fcrdns(iid, "mx1", "example.com")?;
  assert_eq!(
    decode_fcrdns(&fqdn, "example.com"),
    Some(("mx1".into(), iid))
  );

  println!("addr={addr}");
  println!("arpa={arpa}");
  println!("fqdn={fqdn}");
  Ok(())
}
```

## Arayüz Açıklamaları

### Prefix64

Büyük uçlu ağ önek baytlarını saklar; oluşturma, içerme kontrolü ve adres birleştirme işlemlerini destekler.

- `from_octets`: Büyük uçlu bayt dizisinden bir `/64` öneki oluşturur.
- `from_ipv6`: Adresin üst 64 bitini alır ve ana makine bitlerini maskeler.
- `octets`: Önek bayt dizisini döndürür.
- `network`: Ana makine bitleri sıfırlanmış ağ segmenti temel adresini döndürür.
- `contains`: Adresin mevcut `/64` öneki kapsamına girip girmediğini kontrol eder.
- `compose`: Öneki ve arayüz tanımlayıcısını birleştirerek tam bir IPv6 adresi oluşturur.

### Korunmuş Tanımlayıcılardan Kaçınma ve Türetme

- `is_reserved_iid`: Alt ağ yönlendiricisi anycast `0`, varsayılan ağ geçidi `1`, düşük bitlerin tamamı sıfır, RFC 5453 korunmuş aralığı, RFC 2526 alt ağ anycast aralığı ve IANA Ethernet EUI-64 korunmuş aralığını işaretler.
- `derive_iid`: Alan adı numarasını ve cebirsel değeri birleştirerek `ihash::hash64` aracılığıyla korunmayan bir arayüz tanımlayıcısını deterministik olarak türetir.
- `iid_from_seed`: Herhangi bir tohumu deterministik olarak korunmayan bir arayüz tanımlayıcısına eşler.

### ip6.arpa. Ters Alan Adı

- `IP6_ARPA_MAX_LEN`: Standart küçük harfli `ip6.arpa.` ters alan adının sabit bayt uzunluğu.
- `encode_ip6_arpa`: Çağırıcı tarafından sağlanan yığın tamponuna küçük harfli, ters sıralanmış yarı baytları ve `.ip6.arpa.` sonekini yazar; yığın tahsisi gerektirmez.
- `decode_ip6_arpa`: `ip6.arpa` alan adını büyük/küçük harf duyarlı olmadan ayrıştırır; tek bir sondaki noktayı içeren veya içermeyen biçimleri kabul eder, geçersiz karakterleri, standart dışı yarı bayt sayılarını ve hatalı sonekleri reddeder.

### Statesiz Ana Makine Adı Kodlama/Kod Çözme

`v6-<16 haneli küçük harf hex>.<host_label>.v6.<root_base>` formatını kullanır.

- `encode_fcrdns`: Etiketlerin ve kök alan adının alan adı standartlarına uygun karakter, boş olmama ve uzunluk kısıtlamalarını doğrular; küçük harfe normalize ettikten sonra ana makine adını çıktılar.
- `decode_fcrdns`: Ana makine adını büyük/küçük harf duyarlı olmadan ayrıştırır ve tek bir sondaki noktaya izin verir; kök alan adını ve etiketleri doğruladıktan sonra küçük harfli ana makine etiketini ve arayüz tanımlayıcısını döndürür.
