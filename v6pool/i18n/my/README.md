# IPv6 /64 prefix pool နှင့် stateless reverse domain name encode/decode

`v6pool` သည် IPv6 `/64` prefix value type၊ reserved interface identifier avoidance နှင့် deterministic derivation၊ `ip6.arpa.` zero-allocation bidirectional encode/decode၊ အပြင် stateless forward-confirmed reverse DNS hostname encode/decode တို့ကို ပေးအပ်သည်။

default မှာ `std` ကို off ထားထားသော်လည်း `no_std` + `alloc` environment တွင် အသုံးပြုနိုင်သည်။ Core encode/decode သည် regex နှင့် serialization framework ကို မမှီခိုဘဲ hash ကို [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) ဖြင့် ပေါင်းစပ်အသုံးပြုသည်။

## အသုံးပြုနည်း

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // address မှ /64 prefix ကို ဖွဲ့စည်းပြီး host bit များကို zero လုပ်။
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("အမှန်ကန်သော IPv6 address"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("အမှန်ကန်သော network segment")
  );

  // non-reserved interface identifier ကို deterministic derivation ဖြင့် တွက်ချက်။
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // stack buffer ပေါ်မှာ ip6.arpa. bidirectional encode/decode လုပ်။
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // stateless forward နှင့် reverse hostname bidirectional round-trip။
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

## Interface မှတ်ချက်

### Prefix64

Big-endian network prefix byte များကို သိမ်းဆည်းပြီး၊ construct၊ containment check နှင့် address compose ကို support လုပ်သည်။

- `from_octets`: Big-endian byte array မှ `/64` prefix ကို construct လုပ်သည်။
- `from_ipv6`: address အထက် 64 bit ကို ဖွတ်ယူပြီး host bit ကို mask လုပ်သည်။
- `octets`: prefix byte array ကို return လုပ်သည်။
- `network`: host bit ကို zero ဖြစ်အောင် ပြောင်းထားသော network base address ကို return လုပ်သည်။
- `contains`: address သည် current `/64` prefix ထဲမှာ ပါဝင်မည်ကို စစ်ဆေးသည်။
- `compose`: prefix နှင့် interface identifier ကို ပေါင်းဆန့်ပေါင်း၍ complete IPv6 address ကို ဖွဲ့စည်းသည်။

### Reserved identifier avoidance နှင့် derivation

- `is_reserved_iid`: subnet router anycast `0`၊ default gateway `1`၊ low-bit all-zero၊ RFC 5453 reserved segment၊ RFC 2526 subnet anycast segment နှင့် IANA Ethernet EUI-64 reserved segment များကို mark လုပ်သည်။
- `derive_iid`: domain name number နှင့် generation ကို ပေါင်းစပ်၍ `ihash::hash64` ဖြင့် non-reserved interface identifier ကို deterministic derivation လုပ်သည်။
- `iid_from_seed`: arbitrary seed မှာ non-reserved interface identifier သို့ deterministic mapping လုပ်သည်။

### ip6.arpa. reverse domain name

- `IP6_ARPA_MAX_LEN`: စံ lowercase `ip6.arpa.` reverse domain name ၏ ပုံသေ byte length။
- `encode_ip6_arpa`: caller က ဖစ်ပေးထားသော stack buffer ထဲမှာ lowercase reversed nibble နှင့် `.ip6.arpa.` suffix ကို write လုပ်ပြီး၊ heap allocation မရှိ။
- `decode_ip6_arpa`: case-insensitively `ip6.arpa` domain name ကို parse လုပ်ပြီး၊ single trailing dot ရှိ/မရှိ ခွင့်ပြု၊ invalid character၊ non-standard nibble count နှင့် wrong suffix ကို reject လုပ်သည်။

### State-မဲ့ hostname encode/decode

`v6-<16-digit lowercase hex>.<host_label>.v6.<root_base>` format ကို အသုံးပြုသည်။

- `encode_fcrdns`: label နှင့် root domain name ၏ DNS RFC character၊ non-empty နှင့် length constraint များကို validate လုပ်ပြီး၊ lowercase ကို normalize ဖြင့် hostname ကို output လုပ်သည်။
- `decode_fcrdns`: case-insensitively hostname ကို parse လုပ်ပြီး single trailing dot ကို ခွင့်ပြု၊ root domain name နှင့် label များကို validate လုပ်ပြီး lowercase host label နှင့် interface identifier ကို return လုပ်သည်။
