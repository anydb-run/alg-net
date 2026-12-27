# Odložišče predpon /64 in brezstanjsko kodiranje ter dekodiranje obrnjenih domenskih imen

`v6pool` ponuja tip vrednosti za predpone IPv6 `/64`, izogibanje rezerviranim identifikatorjem vmesnikov in njihovo deterministično izpeljavo, dvostransko kodiranje in dekodiranje `ip6.arpa.` brez dodeljevanja virov ter brezstanjsko kodiranje in dekodiranje obrnjenih DNS-imen gostiteljev s potrditvijo v naprej.

Tudi kadar je `std` privzeto izklopljen, je knjižnico mogoče uporabljati v okolju `no_std` z `alloc`. Osnovno kodiranje in dekodiranje ne sta odvisna od regularnih izrazov ali ogrodij za serializacijo; za hasiranje se enotno uporablja [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Uporaba

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Iz naslova sestavi /64 predpono in izniči gostiteljske bite.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("veljaven naslov IPv6"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("veljavno omrežje")
  );

  // Deterministično izpeljite identifikator vmesnika, ki ni rezerviran.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Na pomnilniškem polju v skladi izvedite dvostransko kodiranje in dekodiranje ip6.arpa.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Dvostransko prehajanje med naprednim in obrnjenim imenom gostitelja brez stanja.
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

## Vmesniki

### Prefix64

Shranjuje omrežne predponske bajte v velikemendanskem zaporedju; podpira ustvarjanje, preverjanje vsebovanosti in združevanje z naslovi.

- `from_octets`: iz polja bajtov v velikemendanskem zaporedju ustvari `/64` predpono.
- `from_ipv6`: iz naslova izloži zgornjih 64 bitov in izniči gostiteljske bite.
- `octets`: vrne polje bajtov predpone.
- `network`: vrne osnovni naslov omrežja z izničeno gostiteljsko komponento.
- `contains`: preveri, ali naslov spada v trenutno `/64` predpono.
- `compose`: združi predpono in identifikator vmesnika v celoten naslov IPv6.

### Izogibanje rezerviranim identifikatorjem in njihova izpeljava

- `is_reserved_iid`: označi omrežni multicast za usmerjevalnike v podomrežju `0`, privzeto prehodno točko `1`, niz z vsemi ničlami v nizkih bitih, rezervirane dele iz RFC 5453, podomrežni multicast del iz RFC 2526 ter rezervirani del EUI-64 za Ethernet po IANA.
- `derive_iid`: na podlagi števila domene in algebre z `ihash::hash64` deterministično izpelje identifikator vmesnika, ki ni rezerviran.
- `iid_from_seed`: poljubno seme deterministično preslika v identifikator vmesnika, ki ni rezerviran.

### Obrnjene domene ip6.arpa.

- `IP6_ARPA_MAX_LEN`: fiksna dolžina v bajtih standardne malečinske obrnjene domene `ip6.arpa.`.
- `encode_ip6_arpa`: v pomnilniško polje v skladi, ki ga zagotovi klicatelj, zapiše malečinske obrnjene polbajte in pripono `.ip6.arpa.`, brez dodeljevanja na kupu.
- `decode_ip6_arpa`: neobčutljivo na velikost črk razčleni domeno `ip6.arpa`, dopušča eno samo končno piko ali njeno odsotnost ter zavrača neveljavne znake, nestandardno število polbajtov in napačne pripone.

### Brezstanjsko kodiranje in dekodiranje imen gostiteljev

Uporablja format `v6-<16-malčinskih-heks>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: preveri, da oznake in korenna domena vsebujejo veljavne domenske znake, niso prazne in ustrezajo omejitvam dolžine; po normalizaciji na male črke vrne ime gostitelja.
- `decode_fcrdns`: neobčutljivo na velikost črk razčleni ime gostitelja in dopušča eno samo končno piko; po preverjanju korenne domene in oznak vrne oznako gostitelja v malih črkah ter identifikator vmesnika.
