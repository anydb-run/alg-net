# Pozi ya Viambishi vya IPv6 /64 na Ukitaji/Udekodaji wa Majina ya Kikoa ya Kinyume Bila Hali

`v6pool` hutoa aina ya thamani ya viambishi vya IPv6 `/64`, kuepuka na kutolea kwa uhakika viambishi vya kiolesura vilivyohifadhiwa, ukitaji/udekodaji wa pande mbili wa `ip6.arpa.` bila kutenga rasilimali, pamoja na ukitaji/udekodaji usio na hali wa majina ya hosti ya DNS ya kinyume wenye uthibitisho wa mbele.

Hata ikiwa `std` imezimwa chini ya chaguo-msingi, bado inaweza kutumiwa katika mazingira ya `no_std` yenye `alloc`. Ukitaji/udekodaji wa msingi hutegemei mifumo ya misimbo ya kawaida wala ya uandikishaji; uhamishaji wa hashi kwa chaguo-msingi hutumia [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Matumizi

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Kutengeneza kiambishi cha /64 kutoka anwani na kuzifanya biti za hosti kuwa sifuri.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("anwani halali ya IPv6"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("kipande halali cha mtandao")
  );

  // Kutolea kwa uhakika kiambishi cha kiolesura kisichohifadhiwa.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Kutekeleza ukitaji/udekodaji wa pande mbili wa ip6.arpa. kwenye nafasi ya akiba ya stack.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Kubadilishana pande mbili bila hali kati ya majina ya hosti ya mbele na ya kinyume.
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

## Maelezo ya Kiolesura

### Prefix64

Huhifadhi baiti za kiambishi cha mtandao katika mpangilio wa big-endian, na huwezesha kutengeneza, kuangalia ukuwepo na kuunganisha anwani.

- `from_octets`: Kutengeneza kiambishi cha `/64` kutoka safu ya baiti za big-endian.
- `from_ipv6`: Kukata biti 64 za juu za anwani na kuficha biti za hosti.
- `octets`: Kurudisha safu ya baiti za kiambishi.
- `network`: Kurudisha anwani ya msingi ya kipande cha mtandao ambako biti za hosti zimefanywa sifuri.
- `contains`: Kuangalia kama anwani iko ndani ya kiambishi cha `/64` hiki.
- `compose`: Kuunganisha kiambishi na kiambishi cha kiolesura ili kutengeneza anwani kamili ya IPv6.

### Kuepuka na Kutolea Viambishi Vilivyohifadhiwa

- `is_reserved_iid`: Huashiria `0` ya anwani ya anycast ya router wa subnet, `1` ya gateway ya chaguo-msingi, biti zote za chini zikiwa sifuri, sehemu zilizohifadhiwa za RFC 5453, sehemu za anycast za subnet za RFC 2526, na sehemu zilizohifadhiwa za IANA za EUI-64 ya Ethernet.
- `derive_iid`: Kwa kuunganisha nambari ya jina la kikoa na aljebra, hutumia `ihash::hash64` kutolea kwa uhakika kiambishi cha kiolesura kisichohifadhiwa.
- `iid_from_seed`: Kwa uhakika kugeuza mbegu yoyote kuwa kiambishi cha kiolesura kisichohifadhiwa.

### Jina la Kikoa la Kinyume la ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Urefu thabiti wa baiti wa jina la kikoa la kinyume la kawaida la `ip6.arpa.` lililoandikwa kwa herufi ndogo.
- `encode_ip6_arpa`: Kuandika nusu-baiti zilizogeuzwa katika mpangilio wa herufi ndogo pamoja na kiambatisho cha `.ip6.arpa.` kwenye nafasi ya akiba ya stack iliyotolewa na mteja, bila kutenga rasilimali kwenye heap.
- `decode_ip6_arpa`: Kudekoda jina la kikoa la `ip6.arpa` bila kujali herufi kubwa au ndogo; huvumilia kuwa na au bila nukta moja ya mwisho, na hukataa herufi zisizoruhusiwa, idadi zisizo za kawaida za nusu-baiti na viambatisho visivyo sahihi.

### Ukitaji/Udekodaji Usio na Hali wa Majina ya Hosti

Hutumia muundo wa `v6-<16位小写hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Hukagua herufi zinazokubalika kulingana na kanuni za majina ya kikoa za lebo na jina la kikoa la msingi, pamoja na masharti ya kutokuwa tupu na urefu; baada ya kuzigeuza zote kuwa herufi ndogo, hutoa jina la hosti.
- `decode_fcrdns`: Kudekoda jina la hosti bila kujali herufi kubwa au ndogo na kuvumilia nukta moja ya mwisho; baada ya kuthibitisha jina la kikoa la msingi na lebo, hurudisha lebo ya hosti iliyogeuzwa kuwa herufi ndogo pamoja na kiambishi cha kiolesura.
