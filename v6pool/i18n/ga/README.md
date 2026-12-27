# Linn réamhthéarmanna IPv6 /64 agus códec ainm cheadáin níos déanta gan stáit

Soláthraíonn `v6pool` cineál luach réamhthéarm IPv6 `/64`, seachaint aitheantóirí comhéagáin ábhartha agus díorthú shuntasach, códec dé-threoshuaigh gan alocáil ardu in `ip6.arpa.`, agus códec ainmneacha ósta DNS níos déanta le dearbhu amuigh gan stáit.

Is féidir é a úsáid in comhthéacs `no_std` le `alloc` nuair a bhíonn `std` dá bhréaghu ar leatais. Ní bhraitheann an phríomh-chódec ar réigiúil ná ar fhrámaíocht sraitheada, agus úsáidtear [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) go coibhneasta don ascaireacht.

## Úsáid

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Cruthaigh réamhthéarma /64 ón áiseacht agus nialaigh na bithanna ósta.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Áiseacht IPv6 dhligheach"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Seoltas líonra dhligheach")
  );

  // Dhíorthaigh aitheantóir comhéagáin neamhábhartha go suntasach.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Cuir códec dé-threoshuaigh ip6.arpa. i gcríath ar bhfréamh na stuapáin.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Téarnach dé-threoshuaigh gan stáit d'ainmneacha ósta tosach agus níos déanta.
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

## Míniú ar an nComhéagán

### Prefix64

Coinníonn bearta móil-eindian den réamhthéarma líonra, agus tacaíonn sé le cruthú, seiceáil ionghabhála agus comhdhéanamh seolta.

- `from_octets`: Cruthaigh réamhthéarma `/64` ó earrán beart móil-eindian.
- `from_ipv6`: Dírigh ar na 64 bith is airde den áiseacht agus mascair na bithanna ósta.
- `octets`: Fillear earrán beart an réamhthéarm.
- `network`: Fillear bonn-seoltas an earnáin líonra le bithanna ósta nialaithe.
- `contains`: Mínigh an bhfuil an t-áiseacht laistigh den réamhthéarma `/64` reatha.
- `compose`: Comhcheangail an réamhthéarma agus an t-aitheantóir comhéagáin chun áiseacht IPv6 iomlán a fhorbairt.

### Seachaint agus Díorthú Aitheantóir Ábhartha

- `is_reserved_iid`: Comharthaíonn eangach an-chomhchuingeachta slis `0`, slís réamhshocraithe `1`, gach bit ísear nialas, earnán ábhartha RFC 5453, earnán eangach slis RFC 2526 agus earnán ábhartha EUI-64 Ethernet IANA.
- `derive_iid`: Comh maith le uimhir ainm cheadáin agus an ginealach, dhíorthaigh aitheantóir comhéagáin neamhábhartha go suntasach trí `ihash::hash64`.
- `iid_from_seed`: Léim síol ar bith go suntasach go haithéantóir comhéagáin neamhábhartha.

### Ainm cheadáin níos déanta ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Fad beart seasta don ainm cheadáin níos déanta caighdeánach íoslitreach `ip6.arpa.`.
- `encode_ip6_arpa`: Scríobh leathbhearta in-ord íoslitreach agus iarmhír `.ip6.arpa.` i mbufrán stuapáin a chuir an glaothóir ar fáil, gan alocáil ardu.
- `decode_ip6_arpa`: Parsaíonn ainm cheadáin `ip6.arpa` gan idirbheartú uacharlitreacha, cheadaíonn pointe deireanach amháin nó gan, díbhain carachtar neamhdhlisteanach, líon leathbhearta neamhchoibhneasta agus iarmhír mícheart.

### Códec Ainm Ósta Gan Stáit

Úsáideann sé an foirmhíneach `v6-<16 digití íoslitreacha hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Seiceál carachtar caighdeánacha ainm cheadáin, neamhfholach agus srianta fad ar an leabel agus ar an gceadán fréimhe; caighnigh go híoslitreach agus ascair an t-ainm ósta.
- `decode_fcrdns`: Parsaíonn ainm ósta gan idirbheartú uacharlitreacha agus cheadaíonn pointe deireanach amháin; tar éis an cheadán fréimhe agus an leabel a sheiceáil, fillear leabel ósta íoslitreach agus aitheantóir comhéagáin.
