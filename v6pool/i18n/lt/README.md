# IPv6 /64 prefiksų baseinas ir bevaldė atvirkštinio domeno kodavimas bei dekodavimas

`v6pool` pateikia IPv6 `/64` prefiksų vertės tipą, nerezervuotų sąsajos identifikatorių išvengimą ir deterministinę išvedimą, nulinio priskyrimo dvikryptį `ip6.arpa.` kodavimą bei dekodavimą, taip pat bevaldį tiesioginio ir atvirkštinio DNS pagrindinio kompiuterio vardo kodavimą bei dekodavimą.

Nors `std` pagal nutylėjimą išjungtas, jį vis tiek galima naudoti `no_std` aplinkoje su `alloc`. Pagrindinis kodavimas ir dekodavimas nepriklauso nuo reguliariųjų išraiškų ar serializavimo karkaso, o maišai visur naudojami iš [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Naudojimas

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Iš adreso sukuriamas /64 prefiksas, o pagrindinio kompiuterio bitai nulinami.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("teisėtas IPv6 adresas"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("teisėtas tinklo segmentas")
  );

  // Deterministiniu būdu išvedamas nerezervuotas sąsajos identifikatorius.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Krūvoje esančiame buferiuje atliekamas dvikryptis ip6.arpa. kodavimas ir dekodavimas.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Bevaldžiai tiesioginiai ir atvirkštiniai pagrindinio kompiuterio vardai keičiami abiem kryptimis.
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

## Sąsajos aprašymas

### Prefix64

Saugo didžiojo pabaigos tvarkos tinklo prefikso baitus ir palaiko konstravimą, priklausomybės tikrinimą bei adresų sujungimą.

- `from_octets`: sukuria `/64` prefiksą iš didžiojo pabaigos tvarkos baitų masyvo.
- `from_ipv6`: ištraukia aukščiausius 64 adresų bitus ir nulina pagrindinio kompiuterio bitus.
- `octets`: grąžina prefikso baitų masyvą.
- `network`: grąžina tinklo segmento bazinį adresą, kurio pagrindinio kompiuterio bitai nulinami.
- `contains`: patikrina, ar adresas priklauso dabartiniam `/64` prefiksui.
- `compose`: sujungia prefiksą ir sąsajos identifikatorių į pilną IPv6 adresą.

### Rezervuotų identifikatorių išvengimas ir išvedimas

- `is_reserved_iid`: žymi subtinklo maršrutizatoriaus anonsinį adresą `0`, numatytąjį šliuzą `1`, visus nulinius apatinius bitus, RFC 5453 rezervuotą segmentą, RFC 2526 subtinklo anonsinį segmentą ir IANA Ethernet EUI-64 rezervuotą segmentą.
- `derive_iid`: sujungia domeno numerį ir generaciją, o per `ihash::hash64` deterministiniu būdu išveda nerezervuotą sąsajos identifikatorių.
- `iid_from_seed`: deterministiniu būdu susieja bet kokį sėklos dydį su nerezervuotu sąsajos identifikatoriumi.

### ip6.arpa. atvirkštinis domenas

- `IP6_ARPA_MAX_LEN`: standartinio mažųjų raidžių `ip6.arpa.` atvirkštinio domeno fiksuotas baitų ilgis.
- `encode_ip6_arpa`: į kviečiančiojo programos dalies suteiktą krūvos buferį įrašo mažųjų raidžių atvirkštinę pusbaitų seką ir `.ip6.arpa.` galūnę, nenaudodamas krūvos paskirstymo.
- `decode_ip6_arpa`: didžiųjų ir mažųjų raidžių atžvilgiu nejautriai analizuoja `ip6.arpa` domeną, leidžia vieną galinį tašką arba jo neturi, atmeta netinkamus simbolius, nestandartinį pusbaitų skaičių ir klaidingas galūnes.

### Bevaldė pagrindinio kompiuterio vardo kodavimas ir dekodavimas

Naudojamas formatas `v6-<16 mažųjų raidžių šešioliktainis>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: patikrina žymų ir pagrindinio domeno standartinius simbolius, nulinio ilgio bei ilgio apribojimus, normalizuoja juos į mažąsias raides ir grąžina pagrindinio kompiuterio vardą.
- `decode_fcrdns`: didžiųjų ir mažųjų raidžių atžvilgiu nejautriai analizuoja pagrindinio kompiuterio vardą ir leidžia vieną galinį tašką, patikrina pagrindinį domeną bei žymas ir grąžina mažųjų raidžių pagrindinio kompiuterio žymą bei sąsajos identifikatorių.
