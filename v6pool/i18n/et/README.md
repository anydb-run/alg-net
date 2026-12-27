# IPv6 /64 eesliitepuur ja staatusevaba tagurpidi domeeni kodeerimine/dekodeerimine

`v6pool` pakub IPv6 `/64` eesliite väärtusetüüpi, reserveeritud liidesetunnuste vältimist ja deterministlikku tuletamist, nullalokatsiooniga kahepoolset `ip6.arpa.` kodeerimist/dekodeerimist ning staatusevaba edasise kinnitusega tagurpidi DNS-i võrgunime kodeerimist/dekodeerimist.

Vaikimisi keelatud `std` puhul on kasutamiseks saadaval `no_std` keskkonnas koos `alloc`-iga. Põhikodeerimine/dekodeerimine ei sõltu regulaaravaldustest ega serialiseerimise raamistikust; hajutuseks kasutatakse ühtlaselt [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Kasutamine

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Konstrueeri aadressist /64 eesliit ja nulli võrgumasinna bitid.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("kehtiv IPv6 aadress"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("kehtiv võrgusegment")
  );

  // Tuleta deterministlikult mittereserveeritud liidesetunnus.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Täida ip6.arpa. kahepoolne kodeerimine/dekodeerimine hunnikupuhvris.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Staatusevaba edasine ja tagurpidi võrgunime kahepoolne teisendamine.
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

## Liidesed

### Prefix64

Salvestab suure baidi järjestusel võrgueesliite baitid ning toetab konstrueerimist, sisaldumise kontrollimist ja aadresside ühendamist.

- `from_octets`: konstrueerib `/64` eesliite suure baidi järjestusel baitide massiivist.
- `from_ipv6`: lõikab aadressi ülemised 64 bitti ja maskeerib võrgumasinna bitid.
- `octets`: tagastab eesliite baitide massiivi.
- `network`: tagastab võrgusegmendi baasaadressi, mille võrgumasinna bitid on nullitud.
- `contains`: kontrollib, kas aadress kuulub käesoleva `/64` eesliidi alla.
- `compose`: ühendab eesliite ja liidesetunnuse täielikuks IPv6 aadressiks.

### Reserveeritud tunnuste vältimine ja tuletamine

- `is_reserved_iid`: märgistab subvõrgu ruuteri anycast-aadressi `0`, vaikimisi värava `1`, madalamate bitide täieliku nulli, RFC 5453 reservsegmendi, RFC 2526 subvõrgu anycast-segmendi ning IANA Etherneti EUI-64 reservsegmendi.
- `derive_iid`: kombineerib domeeninumbri ja algebra ning tuletab `ihash::hash64` abil deterministlikult mittereserveeritud liidesetunnuse.
- `iid_from_seed`: kaardistab suvalise seemne deterministlikult mittereserveeritud liidesetunnuseks.

### ip6.arpa. tagurpidi domeen

- `IP6_ARPA_MAX_LEN`: standardse väiketähtedega `ip6.arpa.` tagurpidi domeeni fikseeritud baitide pikkus.
- `encode_ip6_arpa`: kirjutab väljakutsuja pakutavasse hunnikupuhvrisse väiketähtedega tagurpidi poolbaidid ja `.ip6.arpa.` lõpuosa, ilma heap-allokeerimiseta.
- `decode_ip6_arpa`: analüüsib `ip6.arpa` domeeni suurtähtedest sõltumatult, lubades ühe lõpupunkti olemasolu või puudumist; lükkab tagasi ebaseaduslikud märgid, ebatavalise poolbaitide arvu ja vale lõpuosa.

### Staatusevaba võrguhosti nime kodeerimine/dekodeerimine

Kasutatakse vormingut `v6-<16-kohaline väiketähtedega hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: kontrollib märgiste ja root-domeeni domeeninime standardile vastavaid tunnuseid, mittetühjuse ning pikkuse piiranguid, normaliseerib väiketähtedeks ja väljastab võrguhosti nime.
- `decode_fcrdns`: analüüsib võrguhosti nime suurtähtedest sõltumatult ja lubab ühe lõpp-punkti, kontrollib root-domeeni ning märgiseid ja tagastab väiketähtedega võrguhosti märgise ning liidese identifikaatori.
