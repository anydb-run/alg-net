# IPv6 /64 Prefix Pool and Stateless Reverse Domain Name Encoding/Decoding

`v6pool` provides an IPv6 `/64` prefix value type, reserved interface identifier avoidance and deterministic derivation, zero-allocation bidirectional encoding/decoding for `ip6.arpa.`, and stateless forward-confirmed reverse DNS hostname encoding/decoding.

By default, `std` is disabled, but it can still be used in a `no_std` environment with `alloc` enabled. The core encoding/decoding logic does not depend on regular expressions or serialization frameworks; hashing is uniformly handled by [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Usage

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Construct a /64 prefix from an address and zero out the host bits.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Valid IPv6 address"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Valid network segment")
  );

  // Deterministically derive a non-reserved interface identifier.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Perform bidirectional ip6.arpa. encoding/decoding on a stack buffer.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Statelessly round-trip between forward and reverse hostnames.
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

## Interface Description

### Prefix64

Stores network prefix bytes in big-endian order, supporting construction, containment checks, and address composition.

- `from_octets`: Constructs a `/64` prefix from a big-endian byte array.
- `from_ipv6`: Truncates the high 64 bits of an address and masks out the host bits.
- `octets`: Returns the prefix as a byte array.
- `network`: Returns the network base address with host bits zeroed.
- `contains`: Determines whether an address belongs to the current `/64` prefix.
- `compose`: Combines a prefix and interface identifier into a full IPv6 address.

### Reserved Identifier Avoidance and Derivation

- `is_reserved_iid`: Marks subnet router anycast `0`, default gateway `1`, all-zero low-order bits, RFC 5453 reserved ranges, RFC 2526 subnet anycast ranges, and IANA Ethernet EUI-64 reserved ranges as reserved.
- `derive_iid`: Combines a domain name index and an algebraic value to deterministically derive a non-reserved interface identifier via `ihash::hash64`.
- `iid_from_seed`: Deterministically maps any seed to a non-reserved interface identifier.

### ip6.arpa. Reverse Domain Name

- `IP6_ARPA_MAX_LEN`: The fixed byte length of a standard lowercase `ip6.arpa.` reverse domain name.
- `encode_ip6_arpa`: Writes lowercase reversed nibbles and the `.ip6.arpa.` suffix into a caller-provided stack buffer, with no heap allocation.
- `decode_ip6_arpa`: Parses an `ip6.arpa` domain name case-insensitively, allowing an optional single trailing dot, and rejects invalid characters, nonstandard nibble counts, and incorrect suffixes.

### Stateless Hostname Encoding/Decoding

Uses the `v6-<16-digit lowercase hex>.<host_label>.v6.<root_base>` format.

- `encode_fcrdns`: Validates labels and root domain for domain-name-compliant characters, non-emptiness, and length constraints, then normalizes to lowercase and outputs the hostname.
- `decode_fcrdns`: Parses the hostname case-insensitively, allows a single trailing dot, and after validating the root domain and labels, returns the lowercase hostname label and interface identifier.
