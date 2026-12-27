# IPv6 /64-prefikspool og stateløs omvendt domenenamnkodeering og -avkoding

`v6pool` tilbyr ein IPv6 `/64`-prefiksvårdtype, unngåing av reserverte grensesnittidentifikatorar og deterministisk utleiing, nullallokerande tovegs kodeering og avkoding av `ip6.arpa.`, samt stateløs forover stadfesta omvendt DNS-vertsnamnkoding og -avkoding.

Når `std` er deaktivert som standard, kan modulen framleis brukast i eit `no_std`-miljø med `alloc`. Kjernekodeeringa og -avkodinga er ikkje avhengige av regulære uttrykk eller serialiseringsrammeverk, og for hashing blir [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) brukt konsekvent.

## Bruk

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Konstruer eit /64-prefiks frå ein adresse og nullstill vertsdelen.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("gyldig IPv6-adresse"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("gyldig nettverkssegment")
  );

  // Utrei ein ikkje-reservert grensesnittidentifikator deterministisk.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Utfør tovegs kodeering og avkoding av ip6.arpa. i ein stakkbuffer.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Stateløs tovegs gang mellom forovergåande og omvendte vertsnamn.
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

## Grensesnittskildring

### Prefix64

Lagrar nettverksprefiksbajt i stor-endian-rekkefølgje og støttar konstruksjon, medlemskapssjekk og samanslåing med adresser.

- `from_octets`: Konstruerer eit `/64`-prefiks frå eit bytearrangement i stor-endian-rekkefølgje.
- `from_ipv6`: Tek dei 64 øvste bitane frå adressa og maskerer bort vertsdelen.
- `octets`: Returnerer prefiksbajtane som eit bytearrangement.
- `network`: Returnerer baseadressa for nettverkssegmentet med vertsdelen nullstilt.
- `contains`: Avgjer om ein adresse høyrer til det gjeldande `/64`-prefikset.
- `compose`: Slår saman prefikset og grensesnittidentifikatoren til ein fullstendig IPv6-adresse.

### Unngåing av reserverte identifikatorar og utleiing

- `is_reserved_iid`: Markerer subnettrouter-anycast `0`, standardgateway `1`, alle nullbitar i lågedelen, reserverte segment etter RFC 5453, subnett-anycast-segment etter RFC 2526 og IANA-reserverte EUI-64-segment for Ethernet.
- `derive_iid`: Utreier deterministisk ein ikkje-reservert grensesnittidentifikator ved å kombinere domenenamnnummer og algebra med `ihash::hash64`.
- `iid_from_seed`: Mappar eit vilkårleg frø deterministisk til ein ikkje-reservert grensesnittidentifikator.

### Omvendt domenenamn for ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Den faste byteleddet for standard omvendte domenenamn i `ip6.arpa.` med små bokstavar.
- `encode_ip6_arpa`: Skriv omvendde halvbyte med små bokstavar og suffikset `.ip6.arpa.` i ein stakkbuffer som kallaren stiller til rådvelde, utan heap-allocering.
- `decode_ip6_arpa`: Avkodar `ip6.arpa`-domenenamn utan skilnad mellom store og små bokstavar, tillèt domenenamn med eller utan eitt avsluttande punkt og avviser ugyldige teikn, ikkje-standard tal på halvbyte og feilaktige suffiks.

### Stateløs kodeering og avkoding av vertsnamn

Brukar formatet `v6-<16-sifra hex med små bokstavar>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Kontrollerer at domenenamsteikn, ikkje-tomme verdiar og lengdrestriksjonar for labelar og rotdomene følgjer domenenamnsstandarden, normaliserer til små bokstavar og skriv ut vertsnamnet.
- `decode_fcrdns`: Avkodar vertsnamn utan skilnad mellom store og små bokstavar og tillèt eitt avsluttande punkt, kontrollerer rotdomene og labelar og returnerer vertsnamlabel og grensesnittidentifikator med små bokstavar.
