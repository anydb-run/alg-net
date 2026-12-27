# IPv6 /64-præfixpulje og stateløs omvendt domænenavnskodning/-afkodning

`v6pool` tilbyder en værditype for IPv6 `/64`-præfikser, undgåelse af reserverede grænsefladeidentifikatorer med deterministisk afledning, nulallokerende tovejskodning/-afkodning af `ip6.arpa.` samt stateløs kodning/-afkodning af fremadrettede bekræftede omvendte DNS-værtsnavne.

Selv når `std` som standard er slået fra, kan den bruges i `no_std`-miljøer med `alloc`. Kernen i kodning/-afkodning er ikke afhængig af regulære udtryk eller serialiseringsrammer; hashing foregår konsekvent via [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Brug

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Konstruer et /64-præfix fra en adresse og nulstil værtbitsene.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("gyldig IPv6-adresse"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("gyldigt netværksegment")
  );

  // Deterministisk afledning af en ikke-reserveret grænsefladeidentifikator.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Udfør tovejskodning/-afkodning af ip6.arpa. i en stakbuffer.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Tovejskonvertering mellem stateløse fremadrettede og omvendte værtsnavne.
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

## Grænsefladedokumentation

### Prefix64

Gemmer netværkspræfixets bytes i big-endian-orden og understøtter konstruktion, medlemskabstjek og sammensætning af adresser.

- `from_octets`: Konstruer et `/64`-præfix ud fra en bytearray i big-endian-orden.
- `from_ipv6`: Afkort adressen til de øverste 64 bit og maskér værtbitsene.
- `octets`: Returnerer præfixets bytearray.
- `network`: Returnerer netværksbasadressen med værtbitsene nulstillet.
- `contains`: Afgør, om en adresse tilhører det aktuelle `/64`-præfix.
- `compose`: Kombinerer præfikset med en grænsefladeidentifikator til en komplet IPv6-adresse.

### Undgåelse og afledning af reserverede identifikatorer

- `is_reserved_iid`: Markerer subnetroutere-anycast `0`, standardgateway `1`, alle nuller i de laveste bit, reserverede segmenter ifølge RFC 5453, subnet-anycast-segmenter ifølge RFC 2526 samt IANA-reserverede segmenter for Ethernet EUI-64.
- `derive_iid`: Afleder deterministisk en ikke-reserveret grænsefladeidentifikator ud fra domænenavnsnummer og algebra via `ihash::hash64`.
- `iid_from_seed`: Kortlægger deterministisk et vilkårligt seed til en ikke-reserveret grænsefladeidentifikator.

### ip6.arpa.-omvendte domænenavne

- `IP6_ARPA_MAX_LEN`: Den faste bytelængde for standardomvendte domænenavne i små bogstaver i formatet `ip6.arpa.`.
- `encode_ip6_arpa`: Skriver omvendte halve bytes i små bogstaver samt suffikset `.ip6.arpa.` i en stakbuffer, som kalderen stiller til rådighed, uden heap-allokering.
- `decode_ip6_arpa`: Fortolker `ip6.arpa`-domænenavne uafhængigt af store og små bogstaver, tillader en eventuel enkelt afsluttende prik og afviser ugyldige tegn, et ikke-standardiseret antal halve bytes samt forkerte suffikser.

### Stateløs kodning/-afkodning af værtsnavne

Bruger formatet `v6-<16 små hex-cifre>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Validerer domænenavnstegn, ikke-tomhed og længdebegrænsninger for labels og roddomænet, normaliserer til små bogstaver og returnerer værtsnavnet.
- `decode_fcrdns`: Fortolker værtsnavnet uafhængigt af store og små bogstaver og tillader en enkelt afsluttende prik, validerer roddomænet og labels og returnerer værtslabelen og grænsefladeidentifikatoren i små bogstaver.
