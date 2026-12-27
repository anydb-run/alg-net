# IPv6 /64 prefiks havuzu və statsız tərs domen adı kodlaşdırma/dekodlaşdırması

`v6pool` IPv6 `/64` prefiks qiymət tipi, qorunan interfeys identifikatorundan qaçınma və deterministik törəmə, `ip6.arpa.` sıfır bölüşdürməli iki istiqamətli kodlaşdırma/dekodlaşdırma və statsız irəli təsdiqlənmiş tərs DNS host adı kodlaşdırma/dekodlaşdırması təqdim edir.

Standart olaraq `std` bağlı olduqda belə `no_std` və `alloc` mühitində istifadə oluna bilər. Əsas kodlaşdırma/dekodlaşdırma düz xətt ifadələrindən və seriyalaşdırma çərçivələrindən asılı deyil; heş vahid şəkildə [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) vasitəsilə həyata keçirilir.

## İstifadə

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Ünvan əsasında /64 prefiks qur və host bitlərini sıfırla.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Düzgün IPv6 ünvanı"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Düzgün şəbəkə segmenti")
  );

  // Qorunmayan interfeys identifikatorunu deterministik törət.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // ip6.arpa. iki istiqamətli kodlaşdırma/dekodlaşdırmasını stek buferində icra et.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Statsız irəli və tərs host adı iki istiqamətli gediş-gəliş.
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

## Interfeys izahı

### Prefix64

Böyük bit sıralı şəbəkə prefiks baytlarını saxlayır; qurma, daxillik yoxlaması və ünvan birləşdirməni dəstəkləyir.

- `from_octets`: Böyük bit sıralı bayt massivindən `/64` prefiks qurur.
- `from_ipv6`: Ünvanın yuxarı 64 bitini kəsir və host bitlərini maskalayır.
- `octets`: Prefiks bayt massivini qaytarır.
- `network`: Host bitləri sıfırlanmış şəbəkə əsas ünvanını qaytarır.
- `contains`: Ünvanın cari `/64` prefiksə aid olduğunu yoxlayır.
- `compose`: Prefiksi və interfeys identifikatorunu birləşdirərək tam IPv6 ünvanı formalaşdırır.

### Qorunan identifikatorlardan qaçınma və törəmə

- `is_reserved_iid`: Alt şəbəkə routeri anokast `0`, defolt qapı `1`, aşağı bitlərdə tam sıfır, RFC 5453 qorunan segment, RFC 2526 alt şəbəkə anokast segmenti və IANA Ethernet EUI-64 qorunan segmenti işarə edir.
- `derive_iid`: Domen nömrəsini və nəsl nömrəsini birləşdirərək `ihash::hash64` vasitəsilə qorunmayan interfeys identifikatorunu deterministik törədir.
- `iid_from_seed`: İstənilən toxumu qorunmayan interfeys identifikatoruna deterministik əks etdirir.

### ip6.arpa. tərs domen adı

- `IP6_ARPA_MAX_LEN`: Standart kiçik hərflə `ip6.arpa.` tərs domen adının sabit bayt uzunluğu.
- `encode_ip6_arpa`: Çağıran tərəfin təmin etdiyi stek buferinə kiçik hərflə tərs növbəli yarımbaytları və `.ip6.arpa.` suffixini yazır; yığın bölüşdürməsi yoxdur.
- `decode_ip6_arpa`: Böyük/kiçik hərf fərqi görmədən `ip6.arpa` domen adını təhlil edir, tək son nöqtənin olmasına və ya olmamasına icazə verir; qanunsuz simvolları, standart olmayan yarımbayt sayını və yanlış suffixi rədd edir.

### Statsız host adı kodlaşdırma/dekodlaşdırması

`v6-<16 kiçik hərflə hex>.<host_label>.v6.<root_base>` formatından istifadə edilir.

- `encode_fcrdns`: Etiketlərin və kök domen adının domen normativ simvollarını, boş olmamığını və uzunluq məhdudiyyətlərini yoxlayır, kiçik hərflərə normallaşdırıb host adı çıxarır.
- `decode_fcrdns`: Böyük/kiçik hərf fərqi görmədən host adını təhlil edir və tək son nöqtəyə icazə verir; kök domen adını və etiketləri yoxlayıb kiçik hərflə host etiketini və interfeys identifikatorunu qaytarır.
