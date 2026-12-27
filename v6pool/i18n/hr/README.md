# Bazen IPv6 /64 predložaka i bezstanjsko kodiranje/dekodiranje obrnutih domena

`v6pool` pruža tip vrijednosti IPv6 `/64` predložaka, izbjegavanje rezerviranih identifikatora sučelja s determinističkim izvođenjem, dvosmjerno kodiranje/dekodiranje `ip6.arpa.` bez dodjele resursa te bezstanjsko naprijed potvrđeno kodiranje/dekodiranje obrnutih DNS naziva hostova.

Iako je `std` zadano isključen, i dalje se može koristiti u okruženjima `no_std` uz `alloc`. Osnovno kodiranje/dekodiranje ne ovisi o regularnim izrazima ni okvirima za serializaciju, a za hasiranje se dosljedno koristi [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Korištenje

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Iz adrese izgradite /64 predložak i nultirajte host bitove.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("valjana IPv6 adresa"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("valjani mrežni segment")
  );

  // Deterministički izvedite nerezervirani identifikator sučelja.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Na staznom spremištu izvršite dvosmjerno kodiranje/dekodiranje ip6.arpa.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Bezstanjski dvosmjerni prijelazi između naprijed i obrnutog naziva hosta.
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

## Opis sučelja

### Prefix64

Čuva bajtove mrežnog predloška u velikom-endijanskom redoslijedu te omogućuje konstrukciju, provjeru sadržaja i spajanje s adresama.

- `from_octets`: Izrađuje `/64` predložak iz niza bajtova u velikom-endijanskom redoslijedu.
- `from_ipv6`: Izvaja prvih 64 bita adrese i maskira host bitove.
- `octets`: Vraća niz bajtova predloška.
- `network`: Vraća baznu adresu mrežnog segmenta s nultiranim host bitovima.
- `contains`: Provjerava pripada li adresa trenutnom `/64` predlošku.
- `compose`: Spaja predložak i identifikator sučelja u cjelovitu IPv6 adresu.

### Izbjegavanje i izvođenje rezerviranih identifikatora

- `is_reserved_iid`: Označava multicast adresu mrežnog rutera `0`, zadanu brigu `1`, niz s isključivo nultim bitovima, rezervirane segmente iz RFC 5453, segmente podmrežnog multicasta iz RFC 2526 te IANA-ini rezervirani segment EUI-64 za Ethernet.
- `derive_iid`: Kombinira broj domena i algebru te pomoću `ihash::hash64` deterministički izvodi nerezervirani identifikator sučelja.
- `iid_from_seed`: Deterministički preslikava proizvoljan sjemeni podatak u nerezervirani identifikator sučelja.

### Obrnuti domeni ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Fiksna duljina u bajtovima standardnog obrnutog domena u malim slovima `ip6.arpa.`.
- `encode_ip6_arpa`: U stazno spremište koje osigurava pozivatelj upisuje obrnute polubajtove u malim slovima i nastavak `.ip6.arpa.`, bez dodjele na hrpi.
- `decode_ip6_arpa`: Neosjetljivo na velike i male slove parsira domenu `ip6.arpa`, dopušta jedan završni točku ili njegov izostanak te odbacuje nevaljane znakove, nestandardan broj polubajtova i pogrešne nastavke.

### Bezstanjsko kodiranje/dekodiranje naziva hostova

Koristi format `v6-<16 malih heksadecimalnih znakova>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Provjerava dopuštene znakove domenskog imena, neotuđenost i duljinu oznaka te korijenskog domena, normalizira ih na male slove i vraća naziv hosta.
- `decode_fcrdns`: Neosjetljivo na velike i male slove parsira naziv hosta i dopušta jedan završni točku, provjerava korijensko domena i oznake te vraća oznaku hosta u malim slovima i identifikator sučelja.
