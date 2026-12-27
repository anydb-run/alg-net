# Póll af IPv6 /64-forskeytum og ástandalaust kóðun og afkóðun afturleitna DNS-heitanna

`v6pool` býður upp á gildategund fyrir IPv6 `/64`-forskeyti, forðun og ákvarðanlega afleiðslu fyrir varðveitt tengilauðkenni, tvíhliða kóðun og afkóðun `ip6.arpa.` án minnisúthlutunar og ástandalausa kóðun og afkóðun afturleitra DNS-heitanna með framstaðfestingu.

Þótt `std` sé sjálfgefið slökkt er mötulegt að nota í `no_std`-umhverfi með `alloc`. Kjarninn í kóðun og afkóðun styður hvorki regluleg mynstur né þræðingarumhverfi og notar [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) fyrir öll hlykkjareikni.

## Notkun

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Smíði /64-forskeyti úr netfangi og stilltu gistingu bitana til núlls.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("gilt IPv6-netfang"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("gilt netkerfi")
  );

  // Afleiðdu ákvarðanlega tengilauðkenni sem ekki er varðveitt.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Framkvæmdu tvíhliða kóðun og afkóðun á ip6.arpa. í stakabúri.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Ástandalaus tvíhliða umskipting á milli fram- og afturleitna netheita.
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

## Tengilskýringar

### Prefix64

Vistar netforskeytisbaða í stórum enda og styður smíði, innihaldsatriðun og samsetningu netfanga.

- `from_octets`: Smíði `/64`-forskeyti úr fylki baða í stórum enda.
- `from_ipv6`: Skurði 64 efstu bita netfangs og huldu gistingu bitana.
- `octets`: Skila baðafylki forskeytisins.
- `network`: Skila grunnnetfangi þar sem gistingu bitarnir eru stilltir á núll.
- `contains`: Greina hvort netfang tilheyri núverandi `/64`-forskeyti.
- `compose`: Sameina forskeyti og tengilauðkenni í fullkomið IPv6-netfang.

### Forðun fyrir varðveitt auðkenni og afleiðsla

- `is_reserved_iid`: Merkir subnet-broadcast `0`, sjálfgefna gátt `1`, alla núllbita í neðri hluta, varðveitta svæði samkvæmt RFC 5453, subnet-broadcast-svæði samkvæmt RFC 2526 og varðveitta EUI-64-svæði IANA fyrir Ethernet.
- `derive_iid`: Afleiðir ákvarðanlega tengilauðkenni sem ekki er varðveitt með því að sameina númer heitis og algebra og nota `ihash::hash64`.
- `iid_from_seed`: Myndar ákvarðanlega tengilauðkenni sem ekki er varðveitt úr hvaða fræi sem er.

### Afturleita ip6.arpa. heiti

- `IP6_ARPA_MAX_LEN`: Fastur fjöldi baða fyrir staðlað, lítið afturheitið `ip6.arpa.`.
- `encode_ip6_arpa`: Skrifar lítið, öfugraðaða helmingabaða og endaáritunina `.ip6.arpa.` í stakabúr sem kallandinn útvegar, án minnisúthlutunar.
- `decode_ip6_arpa`: Greinir `ip6.arpa`-heiti ónæmt fyrir stórum og litlum bókstöfum, leyfir með eða án einnar endaáritunar, hafnar ógildum stöfum, óvenjulegum fjölda helmingabaða og röngum endaáritunum.

### Ástandalaus kóðun og afkóðun netheita

Nýtir sniðið `v6-<16 stærlitla hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Athugar að heitamerki og rót heitis uppfylli staðlaða stafskilyrði, séu ekki tóm og hafi réttu lengdina; staðlaðar síðan í lítið og skilar netheiti.
- `decode_fcrdns`: Greinir netheiti ónæmt fyrir stórum og litlum bókstöfum og leyfir eina endaáritun; athugar rót heitis og heitamerki og skilar lítilbókstafa heitamerki og tengilauðkenni.
