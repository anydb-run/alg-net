# IPv6 /64 prefiksu baseins un bezstāvokļa reversā domēna vārda kodēšana un dekodēšana

`v6pool` nodrošina IPv6 `/64` prefiksu vērtību tipu, rezervēto saskarnes identifikatoru apskaidrošanu un deterministisku izveidi, `ip6.arpa.` divvirzienu kodēšanu un dekodēšanu bez atmiņas piešķiršanas, kā arī bezstāvokļa tiešās un reversās DNS domēna vārdu kodēšanu un dekodēšanu.

Noklusējuma izslēgta `std` režīmā to joprojām var izmantot `no_std` vidē ar `alloc`. Galvenā kodēšanas un dekodēšanas funkcionalitāte nav atkarīga no regulārajām izteiksmēm vai serializācijas ietvara; hašēšanai vienoti tiek izmantots [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Izmantošana

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Izveido /64 prefiksu no adreses un nullē saimniekbitus.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("derīga IPv6 adrese"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("derīgs tīkla segments")
  );

  // Deterministiski izveido nerezervētu saskarnes identifikatoru.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Izpilda ip6.arpa. divvirzienu kodēšanu un dekodēšanu steka buferī.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Bezstāvokļa tiešā un reversā domēna vārda abpusēja pārveidošana.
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

## Saskarnes apraksts

### Prefix64

Saglabā lielo bitemu secībā tīkla prefiksa baitus un nodrošina prefiksa izveidi, ietveršanas pārbaudi un adreses apvienošanu.

- `from_octets`: izveido `/64` prefiksu no lielo bitemu secībā sakārtota baitu masīva.
- `from_ipv6`: izgriež adreses augšējos 64 bitus un maskē saimniekbitus.
- `octets`: atgriež prefiksa baitu masīvu.
- `network`: atgriež tīkla segmenta bāzes adresi ar nullētiem saimniekbitiem.
- `contains`: pārbauda, vai adrese pieder pašreizējam `/64` prefiksam.
- `compose`: apvieno prefiksu ar saskarnes identifikatoru, izveidojot pilnīgu IPv6 adresi.

### Rezervēto identifikatoru apskaidrošana un izveide

- `is_reserved_iid`: atzīmē apakštīkla maršrutētāja broadcast adresi `0`, noklusējuma vārteju `1`, zemos bitus ar nullēm, RFC 5453 rezervētos segmentus, RFC 2526 apakštīkla broadcast segmentus un IANA Ethernet EUI-64 rezervētos segmentus.
- `derive_iid`: apvieno domēna numuru ar algebrisku vērtību un ar `ihash::hash64` deterministiski izveido nerezervētu saskarnes identifikatoru.
- `iid_from_seed`: deterministiski kartē jebkuru sēklu uz nerezervētu saskarnes identifikatoru.

### ip6.arpa. reversais domēns

- `IP6_ARPA_MAX_LEN`: standarta mazo burtu `ip6.arpa.` reversā domēna fiksētais baitu garums.
- `encode_ip6_arpa`: ieraksta izsaukēja nodrošinātajā steka buferī mazos burtos, apgrieztā secībā sakārtotos pusbaitus un pieturu `.ip6.arpa.`; bez atmiņas piešķiršanas kaudz
- `decode_ip6_arpa`: reģistra neatkarīgi analizē `ip6.arpa` domēna vārdu, pieļaujot vienu vai nevienu beigu punktu, noraidot nelikumīgus rakstzīmes, nestandarta pusoktetu skaitu un kļūdainu sufiksu.

### Stāvokli nesaturoša hosta nosaukuma kodēšana un dekodēšana

Izmanto formātu `v6-<16 zīmju mazi sešpadsmitnieka cipari>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: pārbauda etiķešu un saknes domēna domēnvārda rakstzīmju atbilstību, netukšumu un gar
- `decode_fcrdns`: nereģistrējot lielo un mazo burtu atšķirību, analizē saimniekdatora nosaukumu un pieļauj vienu galapunktu; pēc saknes domēna un etiķešu validēšanas atgriež saimniekdatora etiķetes mazajos burtos un saskarnes identifikatoru.
