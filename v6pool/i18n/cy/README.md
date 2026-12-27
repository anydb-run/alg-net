# Pwmp Blaenllaw IPv6 /64 a Chodiwyr/Dadgodiwyr Parth Gwrthdro Heb Ddefnyddio Cyflwr

Mae `v6pool` yn darparu math gwerth blaenllaw IPv6 `/64`, osgodi nodiannau rhyngwyneb wedi'u cadw a deillio pendant, codio/dadgodio dwyochrog `ip6.arpa.` heb neilltuo, a chodio/dadgodio enw gwestai DNS gwrthdro heb ddefnyddio cyflwr gyda chadarnhad blaenllaw.

Pan fo `std` wedi'i analluogi yn ddiofyn, gellir ei ddefnyddio o hyd mewn amgylchedd `no_std` gyda `alloc`. Nid yw'r craidd codio/dadgodio'n dibynnu ar adran rheolaidd na fframwaith seilio; defnyddir [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) ar gyfer holl wasgaru.

## Defnydd

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Adeiladu blaenllaw /64 o gyfeiriad a sero'r bitiau gwestai.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Cyfeiriad IPv6 dilys"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Rhanbarth rhwydwaith dilys")
  );

  // Deillio nodiant rhyngwyneb nad yw wedi'i gadw yn ddendant.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Gweithredu codio/dadgodio dwyochrog ip6.arpa. ar ffwythiant stac.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Troi'n ôl ac ymlaen rhwng enw gwestai blaenllaw a gwrthdro heb ddefnyddio cyflwr.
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

## Disgrifiad o'r Rhyngwyneb

### Prefix64

Arbed byteiau blaenllaw rhwydwaith mewn trefn mawr-end, gyda chymorth ar gyfer adeiladu, gwirio aelodaeth a chydio cyfeiriadau.

- `from_octets`: Adeiladu blaenllaw `/64` o ffeithlen o fydau mewn trefn mawr-end.
- `from_ipv6`: Tynnu'r 64 bit uchaf o'r cyfeiriad a maskio'r bitiau gwestai.
- `octets`: Dychwelyd ffeithlen o fydau'r blaenllaw.
- `network`: Dychwelyd cyfeiriad sylfaenol y rhanbarth rhwydwaith gyda'r bitiau gwestai wedi'u sero.
- `contains`: Gwneud penderfyniad a yw cyfeiriad yn perthyn i'r blaenllaw `/64` presennol.
- `compose`: Cyfuno'r blaenllaw â nodiant rhyngwyneb i ffurfio cyfeiriad IPv6 cyflawn.

### Osgodi a Deillio Nodiannau Wedi'u Cadw

- `is_reserved_iid`: Marcio broadcast rhwydweithwyr is-rwydwaith `0`, y drws mewnol diofyn `1`, y bitiau isaf i gyd yn sero, y segmentau wedi'u cadw yn RFC 5453, y segmentau broadcast is-rwydwaith yn RFC 2526, a'r segmentau EUI-64 Ethernet wedi'u cadw gan IANA.
- `derive_iid`: Cyfuno rhif y parth ag algebra i ddeillio nodiant rhyngwyneb nad yw wedi'i gadw yn ddendant drwy `ihash::hash64`.
- `iid_from_seed`: Mapio unrhyw had yn ddendant i nodiant rhyngwyneb nad yw wedi'i gadw.

### Parth Gwrthdro ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Hyd byte sefydlog y parth gwrthdro safonol `ip6.arpa.` mewn llythrennau bach.
- `encode_ip6_arpa`: Ysgrifennu hanner-bydau gwrthdro mewn llythrennau bach a'r ôl-ddodiad `.ip6.arpa.` i ffwythiant stac a ddarperir gan y galwr, heb neilltuo heap.
- `decode_ip6_arpa`: Dadgodio parth `ip6.arpa` heb ystyried achos llythrennau, gan ganiatáu un dot terfynol neu beidio, a gwrthod nodiannau anghyfreithlon, niferoedd hanner-bydau anghyffredin ac ôl-ddodiadau anghywir.

### Codio/Dadgodio Enw Gwestai Heb Ddefnyddio Cyflwr

Defnyddio'r fformat `v6-<16 digon hex llythrennau bach>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Gwirio nodiannau'r label a'r parth sylfaenol yn erbyn cymeriadau dilys, gwirio nad ydynt yn wag ac y maent o fewn y terfynau hyd, ac allbynnu'r enw gwestai wedi'i unffurfio i lythrennau bach.
- `decode_fcrdns`: Dadgodio'r enw gwestai heb ystyried achos llythrennau a chaniatáu un dot terfynol, gwirio'r parth sylfaenol a'r labelau, ac yna dychwelyd label gwestai mewn llythrennau bach a'r nodiant rhyngwyneb.
