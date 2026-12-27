# IPv6 /64 prefiks ombori va holatsiz teskari domen nomlarini kodlash-dekodlash

`v6pool` IPv6 `/64` prefiksi qiymat turi, saqlab qoʻyilgan interfeys identifikatorlaridan qochish va ularni belgilangan tartibda keltirib chiqarish, `ip6.arpa.` uchun yigʻma xotiradan talab qilmaydigan ikki tomonlama kodlash-dekodlash hamda holatsiz toʻgʻri va teskari DNS host nomlarini kodlash-dekodlash imkoniyatlarini taqdim etadi.

`std` oʻchirilgan boʻlsa ham, `no_std` va `alloc` muhitida ishlatish mumkin. Asosiy kodlash-dekodlash mexanizmlari muntazam ifodalar va serializatsiya tizimlariga bogʻliq emas; barcha xeshlashlar uchun [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) ishlatiladi.

## Ishlatish

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Manzildan /64 prefiksini tuzib, host bitlarini nolga tenglash.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("qonuniy IPv6 manzili"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("qonuniy tarmoq segmenti")
  );

  // Saqlab qoʻyilmagan interfeys identifikatorini belgilangan tartibda keltirib chiqarish.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Stek buferida ip6.arpa. uchun ikki tomonlama kodlash-dekodlashni bajarish.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Host nomlarini holatsiz toʻgʻri va teskari yoʻnalishda oʻzaro almashtirish.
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

## Interfeys tavsifi

### Prefix64

Katta endian tartibidagi tarmoq prefiksi baytlarini saqlaydi; tuzish, tarkibga kirishini tekshirish va manzillarni birlashtirishni qoʻllab-quvvatlaydi.

- `from_octets`: Katta endian tartibidagi baytlar massividan `/64` prefiksini tuzadi.
- `from_ipv6`: Manzilning yuqori 64 bitini ajratib oladi va host bitlarini tozalaydi.
- `octets`: Prefiks baytlari massivini qaytaradi.
- `network`: Host bitlari nolga tenglangan tarmoq segmentining asosiy manzilini qaytaradi.
- `contains`: Manzil joriy `/64` prefiksiga tegishli ekanini aniqlaydi.
- `compose`: Prefiksni interfeys identifikatori bilan birlashtirib, toʻliq IPv6 manzilini hosil qiladi.

### Saqlab qoʻyilgan identifikatorlardan qochish va ularni keltirib chiqarish

- `is_reserved_iid`: Subnet router anycast `0`, standart gateway `1`, past bitlari butunlay nol, RFC 5453 saqlab qoʻyilgan segmenti, RFC 2526 subnet anycast segmenti hamda IANA Ethernet EUI-64 saqlab qoʻyilgan segmentini belgilaydi.
- `derive_iid`: Domen nomi raqami va algebrani birlashtirib, `ihash::hash64` orqali saqlab qoʻyilmagan interfeys identifikatorini belgilangan tartibda keltirib chiqaradi.
- `iid_from_seed`: Ixtiyoriy seedni saqlab qoʻyilmagan interfeys identifikatoriga belgilangan tartibda akslantiradi.

### ip6.arpa. teskari domeni

- `IP6_ARPA_MAX_LEN`: Standart kichik harfli `ip6.arpa.` teskari domen nomining doimiy bayt uzunligi.
- `encode_ip6_arpa`: Chaqiruvchi tomonidan taqdim etilgan stek buferiga kichik harfli, teskari tartibdagi yarim baytlar hamda `.ip6.arpa.` qoʻshimchasini yozadi; yigʻma xotiradan foydalanilmaydi.
- `decode_ip6_arpa`: `ip6.arpa` domen nomini katta-kichik harflarni hisobga olmagan holda tahlil qiladi; yakuniy nuqta boʻlishi yoki boʻlmasligi mumkin, ammo nojoʻya belgilar, standartga mos kelmaydigan yarim baytlar soni va notoʻgʻri qoʻshimchalarni rad etadi.

### Holatsiz host nomlarini kodlash-dekodlash

`v6-<16-bit kichik hex>.<host_label>.v6.<root_base>` formatidan foydalanadi.

- `encode_fcrdns`: Belgilar va ildiz domen nomining domen standartlariga muvofiq belgilar, boʻsh boʻlmaslik hamda uzunlik talablarini tekshiradi; kichik harflarga standartlashtirib, host nomini chiqaradi.
- `decode_fcrdns`: Host nomini katta-kichik harflarni hisobga olmagan holda tahlil qiladi va yakuniy nuqtani ruxsat etadi; ildiz domen nomini va belgilarni tekshirgach, kichik harfli host belgisi hamda interfeys identifikatorini qaytaradi.
