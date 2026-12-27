# Grupi i prefikseve IPv6 /64 dhe kodimi/dekodimi i paanshëm i emrave të domenit të kundërt

`v6pool` ofron llojin e vlerës së prefiksit IPv6 `/64`, shmangien e identifikuesve të rezervuar të ndërfaqes dhe nxjerrjen deterministe, kodimin/dekodimin dydrejtimësh me alokim zero të `ip6.arpa.`, si dhe kodimin/dekodimin e paanshëm të emrave të hostit DNS me konfirmim të drejtpërdrejtë.

Edhe kur `std` është çaktivizuar si parazgjedhje, mund të përdoret në mjedisin `no_std` me `alloc`. Kodimi/dekodimi bazë nuk varet nga shprehjet e rregullta as nga kuadrat e serializimit; për hasimin përdoret në mënyrë të unifikuar [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Përdorimi

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Ndërtoni prefiksin /64 nga adresa dhe zerojini bitët e hostit.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Adresë IPv6 e ligjshme"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Segment rrjeti i ligjshëm")
  );

  // Nxirrni në mënyrë deterministe një identifikues të ndërfaqes që nuk është i rezervuar.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Ekzekutoni kodimin/dekodimin dydrejtimësh të ip6.arpa. në një tampon të stivës.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Pa gjendje: rrugëzim dyanshëm i emrit të hostit, drejtë e kundërt.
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

## Përshkrimi i ndërfaqes

### Prefix64

Mban bajtët e prefiksit rrjetor në renditje big-endian; mbështet ndërtimin, kontrollin e përmbajtjes dhe bashkimin me adresa.

- `from_octets`: Ndërton prefiksin `/64` nga një vektor bajtësh në renditje big-endian.
- `from_ipv6`: Pre 64 bitët e sipërm të adresës dhe i maskon bitët e hostit.
- `octets`: Kthen vektorin e bajtëve të prefiksit.
- `network`: Kthen adresën bazë të segmentit rrjetor, me bitët e hostit të vendosur në zero.
- `contains`: Kontrollon nëse adresa i përket prefiksit `/64` aktual.
- `compose`: Bashkon prefiksin me identifikuesin e ndërfaqes për të krijuar adresën e plotë IPv6.

### Shmangia dhe nxjerrja e identifikuesve të rezervuar

- `is_reserved_iid`: Shënon anycast i routerit të nënrrjetit `0`, gateway-in parazgjedhor `1`, rastin kur të gjithë bitët e poshtëm janë zero, segmentin e rezervuar sipas RFC 5453, segmentin anycast të nënrrjetit sipas RFC 2526 dhe segmentin e rezervuar IANA për EUI-64 të Ethernet-it.
- `derive_iid`: Bashkon numrin e domenit me gjenerimin dhe nxjerr në mënyrë deterministe, përmes `ihash::hash64`, një identifikues të ndërfaqes që nuk është i rezervuar.
- `iid_from_seed`: Mapon në mënyrë deterministe çfarëdo farë në një identifikues të ndërfaqes që nuk është i rezervuar.

### Domeni i kundërt ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Gjatësia fikse në bajte e domenit të kundërt të zakonshëm me shkronja të vogla `ip6.arpa.`.
- `encode_ip6_arpa`: Shkruan në tamponin e stivës të siguruar nga thirrësi gjysmëbajtët e përmbysur me shkronja të vogla dhe prapashtesën `.ip6.arpa.`, pa alokim në heap.
- `decode_ip6_arpa`: Dekodon emrin e domenit `ip6.arpa` pa dalluar shkronjat e mëdha nga të vegjëlit; lejon një pikë të fundit ose mungesën e saj, por refuzon karakteret e pavlefshme, numrin e pasaktë të gjysmëbajtëve dhe prapashtesat e gabuara.

### Kodimi/dekodimi i paanshëm i emrit të hostit

Përdor formatin `v6-<16-bit hex me shkronja të vogla>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Kontrollon karakteret e lejuara sipas rregullave të emërtimit të domenit, kufizimet mbi moszhvrimin dhe gjatësinë e etiketave dhe të domenit rrënjë; pas normalizimit në shkronja të vogla, kthen emrin e hostit.
- `decode_fcrdns`: Dekodon emrin e hostit pa dalluar shkronjat e mëdha nga të vegjëlit dhe lejon një pikë të fundit; pas kontrollit të domenit rrënjë dhe etiketave, kthen etiketën e hostit me shkronja të vogla dhe identifikuesin e ndërfaqes.
