# IPv6 /64 aurrefixen putzua eta egoerarik gabeko DNS atzerako izenaren kodetzea-deskodetzea

`v6pool`-k IPv6 `/64` aurrefixen balio-mota, interfaze-identifikatzaile erreserbatuetatik ihes egitea eta deribazio determinista, `ip6.arpa.` heap-eko esleipenik gabeko bi norabideko kodetzea-deskodetzea, eta egoerarik gabeko aurrerako berrespena eta DNS atzerako ostalari-izenaren kodetzea-deskodetzea eskaintzen ditu.

`std` desaktibatuta dagoenean ere, `no_std` ingurunean `alloc` gehituta erabil daiteke. Kodetze-deskodetzearen muinak ez du erregularren edo serializazio-egonarren menderik; hashtxei dagokienez, [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) erabiltzen du beti.

## Erabilera

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Helbide batetik /64 aurrefixua eraiki eta ostalari-bitak zeroetara ezarri.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("IPv6 helbide balioa"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("sare-sail balioa")
  );

  // Interfaze-identifikatzaile ez-erreserbatuak deribatu deterministeki.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Stack-ko bufer batean ip6.arpa. bi norabideko kodetzea-deskodetzea egin.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Egoerarik gabeko ostalari-izenaren bi norabideko trantsizioa.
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

## Interfazearen deskribapena

### Prefix64

Big-endian ordenako sare-aurrefixuaren byteak gordetzen ditu, eta eraikuntza, barne-kontroleko egiaztapena eta helbideen konposizioa ahalbidetzen ditu.

- `from_octets`: big-endian ordenako byte-array batetik `/64` aurrefixua eratzen du.
- `from_ipv6`: helbidearen 64 bit gorenen zatia hartzen du eta ostalari-bitak maskaratzen ditu.
- `octets`: aurrefixuaren byte-arraya itzultzen du.
- `network`: ostalari-bitak zeroetara ezarritako sare-saileko oinarrizko helbidea itzultzen du.
- `contains`: helbidea egungo `/64` aurrefixuaren barruan dagoen egiaztatzen du.
- `compose`: aurrefixua eta interfaze-identifikatzailea konposatu eta IPv6 helbide oso bat sortzen du.

### Interfaze-identifikatzaile erreserbatuetatik ihes egitea eta deribazioa

- `is_reserved_iid`: azpisareko eruteraren anitz-helbideko `0`, lehenetsitako atebideko `1`, beheko bit guztiak zero direnak, RFC 5453ren erreserbatutako atalak, RFC 2526ren azpisareko anitz-helbideko atalak eta IANAren Ethernet EUI-64 erreserbatutako atalak markatzen ditu.
- `derive_iid`: domeinu-zenbaki bat eta aljebra konbinatu, eta `ihash::hash64` bidez interfaze-identifikatzaile ez-erreserbatu bat deribatzen du deterministeki.
- `iid_from_seed`: edozein hasierako balio interfaze-identifikatzaile ez-erreserbatu batera mapatzen du deterministeki.

### ip6.arpa. DNS atzerako domeinua

- `IP6_ARPA_MAX_LEN`: `ip6.arpa.` atzerako domeinu estandar txiki-kasuko byte-luzera finkoa.
- `encode_ip6_arpa`: deitzaileak eskainitako stack-buferran txiki-kasuko erdi-byteak alderantziz idatzi eta `.ip6.arpa.` sufixa gehitzen du, heap-ean inolako esleipenik egin gabe.
- `decode_ip6_arpa`: `ip6.arpa` domeinua kasu-aldakortasunarekiko sentikortasunik gabe deskodetzen du; amaierako puntu bakarra izan edo ez izan daiteke, baina karaktere baliogabeak, erdi-byte kopuru ez-estandarrak eta sufixa okerrak baztertzen ditu.

### Egoerarik gabeko ostalari-izenaren kodetzea-deskodetzea

`v6-<16 bit txiki-kasuko hex>.<host_label>.v6.<root_base>` formatua erabiltzen du.

- `encode_fcrdns`: etiketen eta erro-domeinuaren DNS arauetako karaktereak egiaztatzen ditu, baita ez-hutsak eta luzera-mugak betetzen dituzten ere; txiki-kasura normalizatu ondoren, ostalari-izena itzultzen du.
- `decode_fcrdns`: ostalari-izena kasu-aldakortasunarekiko sentikortasunik gabe deskodetzen du eta amaierako puntu bakarra onartzen du; erro-domeinua eta etiketak egiaztatu ondoren, txiki-kasuko ostalari-etiketa eta interfaze-identifikatzailea itzultzen ditu.
