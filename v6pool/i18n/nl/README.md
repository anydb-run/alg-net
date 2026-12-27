# IPv6 /64-prefeexpool en stateless omgekeerde domeinnaamcodering en -decodering

`v6pool` biedt een IPv6 `/64`-prefixwaarde-type, reservering van interface-identificatoren om conflicten te vermijden en deterministische afleiding, zero-allocation bidirectionele codering en decodering voor `ip6.arpa.`, en stateless forward-confirmed reverse DNS-hostnaamcodering en -decodering.

Zelfs wanneer `std` standaard is uitgeschakeld, kan de bibliotheek nog worden gebruikt in `no_std`-omgevingen met `alloc`. De kerncodering en -decodering zijn niet afhankelijk van reguliere expressies of serialisatieframeworks; voor hashing wordt uniform [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) gebruikt.

## Gebruik

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Bouw een /64-prefix op uit een adres en nul de hostbits.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Geldig IPv6-adres"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Geldig netwerksegment")
  );

  // Leid een niet-gereserveerde interface-identificator deterministisch af.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Voer bidirectionele ip6.arpa.-codering en -decodering uit in een stackbuffer.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Bidirectionele conversie tussen stateless forward- en reverse hostnamen.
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

## Interfacebeschrijving

### Prefix64

Bewaart de big-endian netwerkprefixbytes en ondersteunt constructie, inclusiecontrole en adressamenvoeging.

- `from_octets`: construeert een `/64`-prefix uit een big-endian bytearray.
- `from_ipv6`: pakt de hoogste 64 bits van het adres en maskert de hostbits.
- `octets`: geeft de prefixbytearray terug.
- `network`: geeft het basisadres van het netwerksegment terug met de hostbits op nul.
- `contains`: bepaalt of een adres tot de huidige `/64`-prefix behoort.
- `compose`: combineert de prefix met een interface-identificator tot een volledig IPv6-adres.

### Vermijding en afleiding van gereserveerde identificatoren

- `is_reserved_iid`: markeert subnetrouter-anycast `0`, de standaardgateway `1`, lage bits allemaal nul, de door RFC 5453 gereserveerde sectie, de door RFC 2526 gereserveerde subnet-anycastsectie en de door IANA gereserveerde Ethernet EUI-64-sectie.
- `derive_iid`: leidt op basis van een domeinnaamnummer en een generatie, via `ihash::hash64`, een niet-gereserveerde interface-identificator deterministisch af.
- `iid_from_seed`: mapt een willekeurige seed deterministisch naar een niet-gereserveerde interface-identificator.

### ip6.arpa.-omgekeerde domeinnamen

- `IP6_ARPA_MAX_LEN`: de vaste bytelengte van een standaard kleine-letter `ip6.arpa.`-omgekeerde domeinnaam.
- `encode_ip6_arpa`: schrijft de kleine-letter omgekeerde nibbles en het `.ip6.arpa.`-suffix in een door de aanroeper verstrekte stackbuffer, zonder heap-allocatie.
- `decode_ip6_arpa`: parset `ip6.arpa`-domeinnamen case-insensitief, accepteert een domeinnaam met of zonder een enkele punt aan het einde, en weigert ongeldige tekens, een niet-standaard aantal nibbles en een onjuist suffix.

### Stateless hostnaamcodering en -decodering

Gebruikt het formaat `v6-<16 kleine-letter hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: valideert de domeinspecifieke tekens, de niet-leegte en de lengtebeperkingen van labels en de rotdomeinnaam, normaliseert naar kleine letters en geeft de hostnaam terug.
- `decode_fcrdns`: parset de hostnaam case-insensitief en accepteert een enkele punt aan het einde; na verificatie van de rotdomeinnaam en labels worden het kleine-letter hostlabel en de interface-identificator teruggegeven.
