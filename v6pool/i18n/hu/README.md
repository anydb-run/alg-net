# IPv6 /64 prefix-pool és állapotmentes fordított domainnév-kódolás/-dekódolás

A `v6pool` IPv6 `/64` prefixérték-típust biztosít a felületazonosítók foglalt értékeinek elkerülésével és determinisztikus levezetésével, az `ip6.arpa.` nullaköltségű, kétirányú kódolásával/-dekódolásával, valamint állapotmentes, előrefelé ellenőrzött fordított DNS-hozzámenév-kódolással/-dekódolással.

Alapértelmezés szerint, még a `std` kikapcsolt állapotában is használható `no_std` környezetben `alloc` bekapcsolásával. A mag kódolása/-dekódolása nem támaszkodik reguláris kifejezésekre vagy sorozatba rendezési keretrendszerekre; a hasheléshez egységesen az [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) használata történik.

## Használat

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Cím alapján /64 prefixet konstruál és nullázza a gazdagépbitet.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Érvényes IPv6-cím"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Érvényes hálózati szegmens")
  );

  // Determinisztikusan levezet egy nem foglalt felületazonosítót.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Az ip6.arpa. kétirányú kódolását/-dekódolását veremhálózaton hajtja végre.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Állapotmentes, kétirányú átmenet a gazdanév és a fordított név között.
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

## Felületleírás

### Prefix64

Nagy végű hálózati prefixbájtokat tárol; támogatja a létrehozást, a tartalmazás vizsgálatát és a címek összeillesztését.

- `from_octets`: nagy végű bájttömbből `/64` prefixet hoz létre.
- `from_ipv6`: levágja a cím első 64 bitjét, és kitakarja a gazdagépbitet.
- `octets`: visszaadja a prefix bájttömbjét.
- `network`: visszaadja a hálózati szegmens al címét, ahol a gazdagépbit nullázva van.
- `contains`: megvizsgálja, hogy a cím az aktuális `/64` prefixhez tartozik-e.
- `compose`: a prefixet és a felületazonosítót egyesíti egy teljes IPv6-címmé.

### Foglalt azonosítók elkerülése és levezetése

- `is_reserved_iid`: megjelöli a hálózati útválasztó anycast-címét (`0`), az alapértelmezett átjárót (`1`), az alacsony bitben teljesen nullás értékeket, az RFC 5453 által fenntartott tartományokat, az RFC 2526 hálózati anycast-tartományát, valamint az IANA Ethernet EUI-64 által fenntartott tartományokat.
- `derive_iid`: a domainnév-számot és az algebrai értéket kombinálva, az `ihash::hash64` segítségével determinisztikusan levezet egy nem foglalt felületazonosítót.
- `iid_from_seed`: tetszőleges magot determinisztikusan nem foglalt felületazonosítóra képez.

### ip6.arpa. fordított domainnév

- `IP6_ARPA_MAX_LEN`: a szabványos kisbetűs `ip6.arpa.` fordított domainnév rögzített bájthossza.
- `encode_ip6_arpa`: a meghívó által biztosított veremhálózaton kisbetűs, megfordított félbájtokat és az `.ip6.arpa.` utótagot ír; nincs halmozásos memóriaigény.
- `decode_ip6_arpa`: a `ip6.arpa` domainnevet kis- és nagybetűtől függetlenül elemzi; elfogadja egy végpontos vagy végpont nélküli formát is, de elutasítja az érvénytelen karaktereket, a nem szabványos félbájtszámot és a hibás utótagot.

### Állapotmentes gazdanév-kódolás/-dekódolás

A `v6-<16 kisbetűs hex>.<host_label>.v6.<root_base>` formátumot használja.

- `encode_fcrdns`: ellenőrzi a címkék és a gyökérdomain szabályos karakterkészletét, valamint a nem üres és hosszúsági korlátokat; kisbetűsre egységesítve adja ki a gazdanév kimenetét.
- `decode_fcrdns`: a gazdanév kis- és nagybetűtől független elemzését végzi, elfogadja egy végpontot; a gyökérdomain és a címkék ellenőrzése után visszaadja a kisbetűs gazdagépcímkét és a felületazonosítót.
