# IPv6-/64-prefiksa baseno kaj senstata kodado/dekodado de inversaj domajnoj

`v6pool` provizas la valoran tipon de IPv6-`/64`-prefiksoj, eviton de rezervitaj interfacaj identigiloj kun determinisma derivado, senalokacian ambaŭdirektan kodadon/dekodadon de `ip6.arpa.`, kaj senstatan kodadon/dekodadon de antaŭen-konfirmaj inversaj DNS-gastnomoj.

Kiam `std` estas defaŭlte malŝaltita, ĝi tamen uzeblas en medio `no_std` kun `alloc`. La kerna kodado/dekodado ne dependas de regulaj esprimoj nek de serialiga kadro; por hasado unuece uziĝas [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Uzado

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Konstruu /64-prefikson el adreso kaj nuligu la gastajn bitojn.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("leĝa IPv6-adreso"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("leĝa retosegmento")
  );

  // Determinisme derivu ne-rezervitan interfacan identigilon.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Efektu ambaŭdirektan kodadon/dekodadon de ip6.arpa. sur staka bufro.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Senstata ambaŭdirekta konvertado inter antaŭenaj kaj inversaj gastnomoj.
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

## Interfaca priskribo

### Prefix64

Konservas grandfinajn retprefikso-bajtojn kaj subtenas konstruadon, enhavokontrolon kaj kunmetadon de adresoj.

- `from_octets`: konstruas `/64`-prefikson el grandfina bajtaro.
- `from_ipv6`: tranĉas la suprajn 64 bitojn de la adreso kaj maskas la gastajn bitojn.
- `octets`: redonas la prefiksan bajtaron.
- `network`: redonas la bazadreson de la retosegmento kun nuligitaj gastaj bitoj.
- `contains`: kontrolas, ĉu adreso apartenas al la nuna `/64`-prefikso.
- `compose`: kunmetas la prefikson kaj la interfacan identigilon en kompletan IPv6-adreson.

### Evito kaj derivado de rezervitaj identigiloj

- `is_reserved_iid`: markas la subretan ruteran ajnaĵon `0`, la defaŭltan pordegon `1`, la malaltajn bitojn tute nulajn, la rezervitajn segmentojn laŭ RFC 5453, la subretajn ajnaĵojn laŭ RFC 2526, kaj la rezervitajn segmentojn de IANA Ethernet EUI-64.
- `derive_iid`: kombinas domajan numeron kaj algebron por determinisme derivi ne-rezervitan interfacan identigilon per `ihash::hash64`.
- `iid_from_seed`: determinisme mapas ajnan semon al ne-rezervita interfaca identigilo.

### Inversa domajno ip6.arpa.

- `IP6_ARPA_MAX_LEN`: la fiksa bajtlongo de norma minuskla inversa domajno `ip6.arpa.`.
- `encode_ip6_arpa`: skribas minusklajn inversigitajn duonbajtojn kaj la sufikson `.ip6.arpa.` en stakan bufron provizitan de la vokanto, sen amasaĝlokado.
- `decode_ip6_arpa`: senkaze analyse analizas domajnon `ip6.arpa`, permesas ĝin kun aŭ sen unu fina punkto, kaj rifuzas nevalidajn signojn, nenormalan nombron da duonbajtoj kaj malĝustan sufikson.

### Senstata kodado/dekodado de gastnomoj

Uzas la formaton `v6-<16-ciferaj minusklaj heksoj>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: validas la normajn signojn de domajnaj nomoj, ne-malplenon kaj longlimojn de etikedoj kaj radika domajno, normaligas al minuskloj kaj poste eligas la gastnomon.
- `decode_fcrdns`: senkaze analizas gastnomon kaj permesas unu finan punkton, validas la radikan domajnon kaj etikedojn, kaj poste redonas minusklan gastetikedon kaj interfacan identigilon.
