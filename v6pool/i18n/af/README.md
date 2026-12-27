# IPv6 /64 voorskotpoel en toestandslose omgekeerde domein-enkoding/dekoding

`v6pool` bied IPv6 `/64`-voorskot-waardetipes, gesarde koppelvlak-identifiseerder-vermyding en deterministiese afleiding, `ip6.arpa.` nul-toewysing bidirectionele enkoding/dekoding, en toestandslose voorwaarts-bekragte omgekeerde DNS gasnaam-enkoding/dekoding.

Wanneer `std` per defeksie af is, kan dit steeds in 'n `no_std`-plus-`alloc`-omgewing gebruik word. Die kern-enkoding/dekoding hang nie van reguliere uitdrukkings of serialiseringsraamwerke af, en stroei gebruik uniform [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Gebruik

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Konstrueer 'n /64-voorskot uit 'n adres en nul die gasbits.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("geldige IPv6-adres"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("geldig netwerksegment")
  );

  // Lei 'n nie-gesarde koppelvlak-identifiseerder deterministies af.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Voer ip6.arpa. bidirectionele enkoding/dekoding op 'n stapelbuffer uit.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Toestandslose voorwaartse en omgekeerde gasnaam dubbelweggaan.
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

## Koppelvlakopskrywing

### Prefix64

Stoor groot-end-netvoorskotblaaie, ondersteun konstruksie, insluitingsteking en adresameingvoeging.

- `from_octets`: Konstrueer 'n `/64`-voorskot uit 'n groot-end-blaaierrey.
- `from_ipv6`: Knip die hoogste 64 bits van die adres af en maskeer die gasbits.
- `octets`: Gee die voorskotblaaierrey terug.
- `network`: Gee die netwerksegment-basisadres met gasbits genule terug.
- `contains`: Stof of die adres aan die huidige `/64`-voorskot behoort.
- `compose`: Samel die voorskot en koppelvlak-identifiseerder tot 'n volledige IPv6-adres.

### Gesarde identifikasie-vermyding en afleiding

- `is_reserved_iid`: Merk ondernet-router anycast `0`, standaard-gateway `1`, lae bits almal nul, RFC 5453 gesarde segment, RFC 2526 ondernet-anycast-segment en IANA-eternet EUI-64 gesarde segment.
- `derive_iid`: Lei 'n nie-gesarde koppelvlak-identifiseerder deterministies af deur domeinverwysing en generasie saam met `ihash::hash64` te gebruik.
- `iid_from_seed`: Kaart enige saad deterministies na 'n nie-gesarde koppelvlak-identifiseerder.

### ip6.arpa. omgekeerde domein

- `IP6_ARPA_MAX_LEN`: Vaste blaaiergting van die standaard kleinletter `ip6.arpa.` omgekeerde domein.
- `encode_ip6_arpa`: Skryf kleinletter omgekeerde halfbytes en die `.ip6.arpa.` agtervoegsel in die roeper se stapelbuffer, sonder hoop-toewysing.
- `decode_ip6_arpa`: Dekodeer die `ip6.arpa` domein hoof- en kleinletterongevoelig, staan een eindpunt of geen toe, en her afgekeurde karakters, nie-standaard halfbyte-tal en verkeerde agtervoegsels.

### Toestandslose gasnaam-enkoding/dekoding

Gebruik die `v6-<16-karakters kleinletter hex>.<host_label>.v6.<root_base>`-formaat.

- `encode_fcrdns`: Valideer domein-standaard karakters, nie-leegheid en lengtebeperkings van etikette en die rooddomein, normaliseer na kleinletters en gee die gasnaam uit.
- `decode_fcrdns`: Dekodeer die gasnaam hoof- en kleinletterongevoelig en staan een eindpunt toe, valideer die rooddomein en etiket en gee die kleinletter-gasetiket en koppelvlak-identifiseerder terug.
