# IPv6 /64-prefikspool og statløs omvendt domene koding/dekoding

`v6pool` leverer IPv6 `/64`-prefiksvårtype, unngåelse og deterministisk derivasjon av reserverte grensesnittsidentifikatorer, `ip6.arpa.` nullallokering toveiss koding/dekoding, samt statløs fremoverbekreftende omvendt DNS-vertsnamnskoding/dekoding.

Med `std` deaktivert som standard kan dette fortsatt brukes i `no_std`-miljøer med `alloc`. Kjernen av koding og avkoding er ikke avhengig av regulære uttrykk eller serialiseringsrammeverk, og hashing bruker konsekvent [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Bruk

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Konstruer /64-prefix fra adressen og nullstill vertbitene.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("gyldig IPv6-adresse"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("gyldig nettverkssegment")
  );

  // Utled en deterministisk, ikke-reservert grensesnittidentifikator.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Utfør toveist koding og avkoding av ip6.arpa. i en stabelbuffer.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Toveis, stamless retur mellom forover- og bakoververtnavn.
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

## Grensesnittbeskrivelse

### Prefix64

Lagre nettverksprefixbyte i big-endian-format, med støtte for konstruksjon, medlemskapssjekk og adressekombinering.

- `from_octets`: Konstruer et `/64`-prefix fra en bytearray i big-endian-format.
- `from_ipv6`: Ta de øverste 64 bitene av adressen og masker bort vertbitene.
- `octets`: Returner prefixets bytearray.
- `network`: Returner nettverksbasadressen med vertbitene nullstilt.
- `contains`: Avgjør om adressen tilhører det aktuelle `/64`-prefixet.
- `compose`: Kombiner prefixet og grensesnittidentifikatoren til en fullstendig IPv6-adresse.

### Unngåelse og utledning av reserverte identifikatorer

- `is_reserved_iid`: Marker subnettrouterens ancast-adresse `0`, standardgatewayen `1`, alle nuller i laveste bitene, reserverte segmenter i RFC 5453, subnett-ancast-segmenter i RFC 2526 samt IANA-reserverte segmenter for Ethernet EUI-64.
- `derive_iid`: Utled en deterministisk, ikke-reservert grensesnittidentifikator ved å kombinere domenenavnnummer og generasjon, gjennom `ihash::hash64`.
- `iid_from_seed`: Avbild et vilkårlig frø deterministisk til en ikke-reservert grensesnittidentifikator.

### ip6.arpa.-bakoverdomener

- `IP6_ARPA_MAX_LEN`: Den faste bytelengden til standardbakoverdomenet `ip6.arpa.` med små bokstaver.
- `encode_ip6_arpa`: Skriv omvendte halvbytt i små bokstaver og suffikset `.ip6.arpa.` i en stabelbuffer som kalleren tilbyr, uten heap-allokering.
- `decode_ip6_arpa`: Parser `ip6.arpa`-domenet uten hensyn til stor- og småbokstaver, tillater med eller uten ett avsluttende punkt, og avviser ugyldige tegn, unormale antall halvbytt og feilaktige suffikser.

### Stamless koding og avkoding av vertnavn

Bruker formatet `v6-<16 hex-siffer i små bokstaver>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Validerer domenespesifikke tegn, ikke-tomhet og lengdebegrensninger for etiketter og rotdomener, normaliserer til små bokstaver og returnerer vertnavnet.
- `decode_fcrdns`: Parser vertnavnet uten hensyn til stor- og småbokstaver og tillater ett avsluttende punkt, validerer rotdomenet og etikettene, og returnerer vertetiketten og grensesnittidentifikatoren i små bokstaver.
