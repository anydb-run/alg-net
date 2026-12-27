# Stòras prìomh-shreathan IPv6 /64 agus de-chòdachadh ainmean-ùghdair ais-thaobh gun staid

`v6pool` a' toirt seachad seòrsa luachan prìomh-shreath IPv6 `/64`, seachnadh shònrachaidhean eadar-aghaidh glèidhte agus dìorthachadh cinnteach, de-chòdachadh dà-thaobhach gun leasachadh air `ip6.arpa.`, agus de-chòdachadh ainm-ùghdair DNS ais-thaobh le dearbhadh air adhart gun staid.

Fiù 's nuair a tha `std` dùinte mar roghainn, faodar a chleachdadh ann an àrainneachd `no_std` le `alloc`. Chan eil am prìomh chòdachadh agus de-chòdachadh an urra ri rèiteach no frèam-sèirealachaidh; tha [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) air a chleachdadh gu aon-ghnàth airson hashaighean.

## Cleachdadh

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Cruthaich prìomh-shreath /64 bho sheòladh agus cuir na bitichean host gu neoni.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("seòladh IPv6 dligheach"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("earrann lìonraidh dligheach")
  );

  // Dìorthaich sònrachadh eadar-aghaidh nach eil glèidhte ann an dòigh chinnteach.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Dèan de-chòdachadh dà-thaobhach airson ip6.arpa. air bhùfair stac.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Gluais air adhart is air ais eadar ainmean-ùghdair gun staid.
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

## Mìneachadh nan eadar-aghaidhean

### Prefix64

Cum faclan-bìodach prìomh-shreath lìonraidh ann an òrdugh big-endian, le taic airson cruthachadh, dearbhadh-inntinne agus co-chur seòlaidhean.

- `from_octets`: Cruthaich prìomh-shreath `/64` bho chlàr faclan-bìodach ann an òrdugh big-endian.
- `from_ipv6`: Gearr na 64 bhìot aig àrd an t-seòlaidh agus cuir masg air na bitichean host.
- `octets`: Cuir air ais clàr faclan-bìodach a' phrìomh-shreath.
- `network`: Cuir air ais seòladh bunaiteach na h-earrann lìonraidh le bitichean host air an suidheachadh gu neoni.
- `contains`: Dèan cinnteach a bheil seòladh taobh a-staigh a' phrìomh-shreath `/64` làithreach.
- `compose`: Co-aonaich am prìomh-shreath agus an t-sònrachadh eadar-aghaidh gu seòladh IPv6 iomlan.

### Seachnadh agus dìorthachadh shònrachaidhean glèidhte

- `is_reserved_iid`: Comharraich `0` airson multicast ruitheadair fo-lìonra, `1` airson gateway bunaiteach, suidheachaidhean far a bheil na bitichean ìosal uile na neoni, earrannan glèidhte a rèir RFC 5453, earrannan multicast fo-lìonra a rèir RFC 2526, agus earrannan glèidhte EUI-64 IANA airson Ethernet.
- `derive_iid`: Cleachd àireamh ainm-ùghdair agus àireamh algebraigeach còmhla gus sònrachadh eadar-aghaidh nach eil glèidhte a dhìorthachadh gu cinnteach le `ihash::hash64`.
- `iid_from_seed`: Mapaich seud sam bith gu sònrachadh eadar-aghaidh nach eil glèidhte ann an dòigh chinnteach.

### Ainm-ùghdair ais-thaobh ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Fad bìodach seasmhach ainm-ùghdair ais-thaobh àbhaisteach `ip6.arpa.` ann am faclan-beaga.
- `encode_ip6_arpa`: Sgrìobh leth-fhàclan ais-thaobh ann am faclan-beaga agus am fo-sgrìobhadh `.ip6.arpa.` ann am bùfair stac a thug an neach-cleachdaidh seachad, gun leasachadh air a' chruach.
- `decode_ip6_arpa`: Dèan de-chòdachadh ainm-ùghdair `ip6.arpa` gun a bhith an urra ri mion-fhiosrachadh, leigeil le puing mu dheireadh no gun phuing, agus dèan diùltadh airson caractaran mì-laghail, àireamhan leth-fhàclan mì-àbhaisteach no fo-sgrìobhaidhean ceàrr.

### De-chòdachadh ainmean-ùghdair gun staid

Cleachd am foirmse `v6-<16-bit hex ann am faclan-beaga>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Dearbh caractaran cearta ainm-ùghdair, nach eil na leubailean fhalamh agus nach eil iad nas fhaide na cuingealachaidhean fada; tarraing iad gu faclan-beaga agus cuir an t-ainm-ùghdair a-mach.
- `decode_fcrdns`: Dèan de-chòdachadh ainm-ùghdair gun a bhith an urra ri mion-fhiosrachadh agus leigeil le puing mu dheireadh; dearbh an t-ainm-ùghdair bunaiteach agus na leubailean, agus cuir air ais leubail ainm-ùghdair ann am faclan-beaga agus an t-sònrachadh eadar-aghaidh.
