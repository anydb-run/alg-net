# Pool IPv6 /64 predfixov a beštátové kódovanie a dekódovanie reverznej domény

`v6pool` poskytuje hodnotový typ IPv6 `/64` predfixu, vyhýbanie sa rezervovaným identifikátorom rozhraní a ich deterministické odvodenie, kódovanie a dekódovanie `ip6.arpa.` bez alokácie v oboch smeroch ako aj beštátové kódovanie a dekódovanie reverzných DNS mien hostí s dopredným potvrdením.

Pri výchozom vypnutom `std` je možné knižnicu používať aj v prostredí `no_std` s `alloc`. Základné kódovanie a dekódovanie nezávisí na regulárnych výrazoch ani sérializačných rámcoch; hasovanie je jednotne riešené prostredníctvom [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Použitie

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Konštrukcia /64 predfixu z adresy a vynulovanie hostiteľských bitov.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("platná IPv6 adresa"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("platný sieťový rozsah")
  );

  // Deterministické odvodenie nerezervovaného identifikátora rozhrania.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Obidvojsmerné kódovanie a dekódovanie ip6.arpa. na stackovej bufere.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Beštátový obidvojsmerný prevod mena hosta v priamom aj reverznom smere.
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

## Popis rozhrania

### Prefix64

Ukladá byte sieťového predfixu v poradí big-endian; podporuje konštrukciu, testovanie inklúzie a zloženie adresy.

- `from_octets`: Konštrukcia `/64` predfixu z big-endian pole bytov.
- `from_ipv6`: Vykrojí horných 64 bitov adresy a maskuje hostiteľské bity.
- `octets`: Vráti pole predfixových bytov.
- `network`: Vráti základnú adresu siete s vynulovanými hostiteľskými bitmi.
- `contains`: Testuje, či adresa patrí do aktuálneho `/64` predfixu.
- `compose`: Zloží predfix a identifikátor rozhrania do celej IPv6 adresy.

### Vyhnutie sa rezervovaným identifikátorom a odvodenie

- `is_reserved_iid`: Označuje ancast sieťového routera `0`, výchozí bránu `1`, nízké bity všetky nulové, rezervované segmenty podľa RFC 5453, ancast sieťový segment podľa RFC 2526 a rezervované segmenty IANA pre Ethernet EUI-64.
- `derive_iid`: Kombinuje číslo domény a generáciu a pomocou `ihash::hash64` deterministicky odvodí nerezervovaný identifikátor rozhrania.
- `iid_from_seed`: Deterministicky zmapuje ľubovoľné semienko na nerezervovaný identifikátor rozhrania.

### Reverzná doména ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Fixná dĺžka v bytoch štandardnej malopísnej reverznej domény `ip6.arpa.`.
- `encode_ip6_arpa`: Do stackovej bufere poskytnutej volajúcou stranou zapíše malopísne obrátené polbyte aj sponu `.ip6.arpa.`, bez heap alokácie.
- `decode_ip6_arpa`: Rozboruje doménu `ip6.arpa` nezávisle na veľkosti písmen, povolí jeden koncový bodka alebo jeho absenciu, odmieta neplatné znaky, nestandardný počet polbytov a nesprávnu sponu.

### Beštátové kódovanie a dekódovanie mien hostí

Používa sa formát `v6-<16 malopísnych hex. cifier>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Overí znaky podľa pravidiel doménového mena, neprázdny stav a dĺžkové obmedzenia pre štítky aj korenovú doménu, normalizuje na malé písmená a vypíše meno hosta.
- `decode_fcrdns`: Rozboruje meno hosta nezávisle na veľkosti písmen a povolí jeden koncový bodka; po overení koreňovej domény a štítkov vráti malopísny štítok hosta a identifikátor rozhrania.
