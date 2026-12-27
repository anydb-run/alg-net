# IPv6 /64-prefixpool och tillståndslös omvänd domännamnskodning/avkodning

`v6pool` tillhandahåller en värde-typ för IPv6 `/64`-prefix, undvikande av reserverade gränssnitts-ID:n med deterministisk härledning, nollallokerande tvåvägs kodning/avkodning för `ip6.arpa.` samt tillståndslös kodning/avkodning av hostnamn för bekräftad omvänd DNS.

Även när `std` är avstängt som standard kan den användas i `no_std`-miljöer med `alloc` aktiverat. Kärnkodningen/avkodningen är oberoende av reguljära uttryck och serialiseringsramverk; för hashning används enhetligt [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Användning

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Konstruera ett /64-prefix från en adress och nollställ värdbitarna.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("giltig IPv6-adress"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("giltigt nätverkssegment")
  );

  // Deterministisk härledning av icke-reserverade gränssnitts-ID:n.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Utför tvåvägs kodning/avkodning av ip6.arpa. i en stackbuffert.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Tvåvägs omvandling mellan tillståndslösa framåtriktade och omvända hostnamn.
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

## Gränssnittsbeskrivning

### Prefix64

Bevarar nätverksprefix i big-endian-ordning och stöder konstruktion, innehållsbedömning samt sammanslagning med adresser.

- `from_octets`: Konstruerar ett `/64`-prefix från en array av big-endian-byter.
- `from_ipv6`: Tar de 64 övre bitarna från adressen och maskerar bort värdbitarna.
- `octets`: Returnerar prefixet som en byterarray.
- `network`: Returnerar nätverksbasadressen med värdbitarna nollställda.
- `contains`: Avgör om en adress tillhör det aktuella `/64`-prefixet.
- `compose`: Slår samman prefixet med ett gränssnitts-ID för att skapa en fullständig IPv6-adress.

### Undvikande av reserverade ID:n och härledning

- `is_reserved_iid`: Markerar subnätverksrouterns broadcast-adress `0`, standardgatewayen `1`, segment med endast nollor i de lägre bitarna, reserverade segment enligt RFC 5453, subnätverksbroadcast-segment enligt RFC 2526 samt IANA-reserverade segment för Ethernet EUI-64.
- `derive_iid`: Härleder deterministiskt ett icke-reserverat gränssnitts-ID genom att kombinera domännamnets nummer med en generation via `ihash::hash64`.
- `iid_from_seed`: Mappar deterministiskt ett godtyckligt seed-värde till ett icke-reserverat gränssnitts-ID.

### ip6.arpa.-omvända domännamn

- `IP6_ARPA_MAX_LEN`: Den fasta bytelängden för ett standardomvänt domännamn i små bokstäver enligt `ip6.arpa.`.
- `encode_ip6_arpa`: Skriver omvända halvbyter i små bokstäver samt suffixet `.ip6.arpa.` i en stackbuffert som anroparen tillhandahåller, utan heap-allokering.
- `decode_ip6_arpa`: Parsar `ip6.arpa`-domännamn oberoende av skiftläge, tillåter valfritt en avslutande punkt och avvisar ogiltiga tecken, icke-standardiserat antal halvbyter samt felaktiga suffix.

### Tillståndslös kodning/avkodning av hostnamn

Använder formatet `v6-<16 tecken i små hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Validerar att domänetiketter och rot-domännamn uppfyller domänstandardens teckenkrav samt krav på icke-tomhet och längd, normaliserar till små bokstäver och returnerar hostnamnet.
- `decode_fcrdns`: Parsar hostnamnet oberoende av skiftläge och tillåter en avslutande punkt, validerar rot-domännamnet och etiketterna samt returnerar hostetiketten och gränssnitts-ID:t i små bokstäver.
