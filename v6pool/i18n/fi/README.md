# IPv6 /64 -etuliitepooli ja tilaton käänteisen domainin koodaus ja dekoodaus

``v6pool`` tarjoaa IPv6 `/64` -etuliite-tyypin, varattujen liitännäismerkintöjen ohituksen ja deterministisen johtamisen, `ip6.arpa.` nollamuistiallokoinnin kaksisuuntaisen koodauksen ja dekoodauksen sekä tilattoman etenevän vahvistuksen käänteisen DNS-isännänimen koodauksen ja dekoodauksen.

Kun `std` on oletuksena pois, kirjastoa voi silti käyttää `no_std` + `alloc` -ympäristössä. Ydin koodaus ja dekoodaus eivät riipu säännöllisistä lausekkeista tai sarjauskehyksistä; hajautus tapahtuu yhdenmukaisesti [ihashin](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) avulla.

## Käyttö

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Rakennetaan /64 -etuliite osoitteesta ja nollataan isäntäbitit.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Kelvollinen IPv6-osoite"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Kelvollinen verkko-osa")
  );

  // Deterministisesti johtetaan ei-varattu liitännäismerkintö.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Suorittaa ip6.arpa. kaksisuuntaisen koodauksen ja dekoodauksen pinovälimuistilla.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Tilaton etenevä ja käänteinen isännänimen kaksisuuntainen kiertomatka.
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

## Rajapintakuvaus

### Prefix64

Tallentaa isona-bittijärjestyksen verkkoetuliitteen tavut. Tukee rakentamista, sisällytystarkistusta ja osoitteen koostamista.

- `from_octets`: Rakentaa `/64` -etuliitteen isona-bittijärjestyksen tavujonosta.
- `from_ipv6`: Poimii osoitteen 64 yläbittiä ja maskeroida isäntäbitit.
- `octets`: Palauttaa etuliitteen tavujonon.
- `network`: Palauttaa isäntäbitit nollatun verkkoperusosoitteen.
- `contains`: Tarkistaa, kuuluuko osoite kyseiseen `/64` -etuliitteeseen.
- `compose`: Yhdistää etuliitteen ja liitännäismerkinnön täydeksi IPv6-osoitteeksi.

### Varattujen merkintöjen ohitus ja johtaminen

- `is_reserved_iid`: Tunnistaa aliverkkoreitittinin anycast-merkinnön `0`, oletusväräyksen `1`, alabittien nollat, RFC 5453 -varausalueen, RFC 2526 aliverkkoreitittinin anycast-alueen sekä IANA Ethernet EUI-64 -varausalueen.
- `derive_iid`: Deterministisesti johtaa ei-varatun liitännäismerkinnön yhdistämällä domainin numeron ja sukupolven ja käyttämällä `ihash::hash64` -hajautusta.
- `iid_from_seed`: Kuvailee minkä tahansa siemenarvon deterministisesti ei-varattuun liitännäismerkintöön.

### ip6.arpa. käänteinen domain

- `IP6_ARPA_MAX_LEN`: Standardin mukaisesti pien kirjaimilla kirjoitetun `ip6.arpa.` käänteisen domainin kiinteä tavupituus.
- `encode_ip6_arpa`: Kirjoittaa kutsujan tarjoamaan pinovälimuistiin pien kirjaimilla käänteisjärjestyksessä asetellut puolitavut ja `.ip6.arpa.` -pääte ilman kasan muistivarauksia.
- `decode_ip6_arpa`: Jäsentelee `ip6.arpa` -domainin erottamatta isoja ja pieniä kirjaimia; sallii yhden lopun pisteen ollessa tai ei; hylkää epäkelot merkit, ei-standardit puolitavujen määrät ja virheelliset pääteet.

### Tilaton isännänimen koodaus ja dekoodaus

Käyttää muotoa `v6-<16 merkkiä, pien kirjaimilla, hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Tarkistaa merkin ja juuridomainin domainin normien mukaiset merkit, ei-tyhjyyden ja pituusrajoitukset, normalisoi pien kirjaimiksi ja tuottaa isännänimen.
- `decode_fcrdns`: Jäsentelee isännänimen erottamatta isoja ja pieniä kirjaimia ja sallii yhden lopun pisteen; tarkistaa juuridomainin ja merkin ja palauttaa pien kirjaimilla kirjoitetun isäntämerkin ja liitännäismerkinnön.
