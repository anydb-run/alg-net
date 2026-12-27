# IPv6 pool /64 předpon a bezstavové kódování/dekódování zpětných doménových jmen

`v6pool` poskytuje typ hodnoty předpony IPv6 `/64`, vyhýbání se rezervovaným identifikátorům rozhraní a jejich deterministický odvod, bezalokační obousměrné kódování/dekódování `ip6.arpa.` a bezstavové kódování/dekódování hostitelských jmen pro přímé potvrzení zpětných DNS záznamů.

I při výchozím vypnutém `std` lze modul používat v prostředí `no_std` s `alloc`. Základní kódování/dekódování nevyžaduje regulární výrazy ani framework pro serializaci; pro hasování se jednotně používá [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Použití

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Z adresy vytvořte předponu /64 a vynulujte hostitelskou část.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("platná adresa IPv6"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("platný síťový segment")
  );

  // Deterministicky odvoďte nevyhrazený identifikátor rozhraní.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Na zásobníkovém bufferu proveďte obousměrné kódování/dekódování ip6.arpa.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Bezstavové přecházení mezi přímým a zpětným hostitelským jménem.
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

## Popis rozhraní

### Prefix64

Uchovává síťovou předponu v big-endianovém pořadí bajtů a umožňuje vytvářet předpony, ověřovat obsah a skládat adresy.

- `from_octets`: Vytvoří předponu `/64` z pole bajtů v big-endianovém pořadí.
- `from_ipv6`: Odstřihne horních 64 bitů adresy a zmaskuje hostitelskou část.
- `octets`: Vrátí pole bajtů předpony.
- `network`: Vrátí základní adresu síťového segmentu s vynulovanou hostitelskou částí.
- `contains`: Určí, zda adresa patří do aktuální předpony `/64`.
- `compose`: Spojí předponu s identifikátorem rozhraní v kompletní adresu IPv6.

### Vyhýbání se a odvozování rezervovaných identifikátorů

- `is_reserved_iid`: Označuje broadcastovou adresu síťového routeru `0`, výchozí bránu `1`, hodnoty s nulami v nižších bitech, rezervované úseky podle RFC 5453, úseky subnet broadcastu podle RFC 2526 a rezervované úseky EUI-64 pro Ethernet podle IANA.
- `derive_iid`: Na základě čísla domény a algebry deterministicky odvodí nevyhrazený identifikátor rozhraní pomocí `ihash::hash64`.
- `iid_from_seed`: Deterministicky převede libovolné semeno na nevyhrazený identifikátor rozhraní.

### Zpětná doménová jména ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Pevná délka v bytech standardního malého zpětného doménového jména `ip6.arpa.`.
- `encode_ip6_arpa`: Zapíše do zásobníkového bufferu poskytnutého volajícím malá převrácená polobajty a příponu `.ip6.arpa.` bez alokace na haldě.
- `decode_ip6_arpa`: Nezávisle na velikosti písmen rozbalí doménu `ip6.arpa`, umožňuje jednu závěrečnou tečku i její absenci a odmítá neplatné znaky, nestandardní počet polobajtů i chybnou příponu.

### Bezstavové kódování/dekódování hostitelských jmen

Používá formát `v6-<16místný malý hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Ověří, zda štítky a doména kořene splňují pravidla pro doménové jméno, nejsou prázdné a mají povolenou délku; po normalizaci na malá písmena vrátí hostitelské jméno.
- `decode_fcrdns`: Nezávisle na velikosti písmen rozbalí hostitelské jméno a umožní jednu závěrečnou tečku; po ověření domény kořene a štítků vrátí hostitelský štítek v malých písmenech a identifikátor rozhraní.
