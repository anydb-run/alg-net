# IPv6 /64 prefix pool at stateless na reverse domain name encoding/decoding

Ang `v6pool` ay nagbibigay ng IPv6 `/64` prefix value type, pag-iwas sa mga reserved interface identifier at deterministic na pagbuo, zero-allocation na two-way encoding/decoding para sa `ip6.arpa.`, pati na rin stateless na forward-confirmed reverse DNS hostname encoding/decoding.

Kahit naka-off ang `std` bilang default, magagamit pa rin ito sa `no_std` na environment na may `alloc`. Ang pangunahing encoding/decoding ay hindi umaasa sa regular expressions o serialization framework; ang hashing ay pare-parehong gumagamit ng [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Paggamit

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Buuin ang /64 prefix mula sa address at i-zero ang mga host bit.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Valid na IPv6 address"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Valid na network segment")
  );

  // Deterministic na pagbuo ng hindi reserved na interface identifier.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Isagawa ang two-way encoding/decoding ng ip6.arpa. sa stack buffer.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Stateless na two-way na pagbabalik-balik sa pagitan ng forward at reverse na hostname.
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

## Mga paliwanag sa interface

### Prefix64

Nag-iimbak ng big-endian network prefix bytes at sumusuporta sa pagbuo, pagsusuri ng pagkakaroon, at pagsasama sa address.

- `from_octets`: Bumuo ng `/64` prefix mula sa big-endian byte array.
- `from_ipv6`: Kunin ang unang 64 bits ng address at i-mask ang mga host bit.
- `octets`: Ibalik ang prefix byte array.
- `network`: Ibalik ang network base address kung saan naka-zero ang mga host bit.
- `contains`: Suriin kung kabilang ang address sa kasalukuyang `/64` prefix.
- `compose`: Pagsamahin ang prefix at interface identifier para maging kumpletong IPv6 address.

### Pag-iwas at pagbuo ng mga reserved identifier

- `is_reserved_iid`: Minamarkahan ang subnet router anycast `0`, default gateway `1`, lahat-ng-zero sa mababang bits, mga reserved segment ng RFC 5453, subnet anycast segment ng RFC 2526, at mga reserved segment ng IANA Ethernet EUI-64.
- `derive_iid`: Gamit ang domain name number at algebra, bumuo nang deterministic ng hindi reserved na interface identifier sa pamamagitan ng `ihash::hash64`.
- `iid_from_seed`: I-map nang deterministic ang anumang seed sa isang hindi reserved na interface identifier.

### ip6.arpa. reverse domain name

- `IP6_ARPA_MAX_LEN`: Ang fixed na haba sa bytes ng standard na lowercase na `ip6.arpa.` reverse domain name.
- `encode_ip6_arpa`: Isulat ang lowercase na reversed na half-bytes at ang `.ip6.arpa.` suffix sa stack buffer na ibinigay ng caller, nang walang heap allocation.
- `decode_ip6_arpa`: I-parse ang `ip6.arpa` domain name nang hindi sensitibo sa case, na pinapayagan ang mayroon o walang iisang trailing dot, at tinatanggihan ang mga ilegal na character, hindi standard na bilang ng half-bytes, at maling suffix.

### Stateless na hostname encoding/decoding

Gumagamit ng format na `v6-<16-bit lowercase hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: I-validate ang mga label at root domain name para sa mga domain-specification character, non-empty, at length constraints; i-normalize sa lowercase at i-output ang hostname.
- `decode_fcrdns`: I-parse ang hostname nang hindi sensitibo sa case at payagan ang isang trailing dot; i-validate ang root domain name at mga label, pagkatapos ay ibalik ang lowercase na host label at interface identifier.
