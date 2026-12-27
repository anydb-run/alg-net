# የ IPv6 /64 ፕሬፊክስ ስብስብ እና ስቴትሌስ የተገላቢጦሽ ዶሜይን ኢንኮዲንግና ዲኮዲንግ

`v6pool` የ IPv6 `/64` ፕሬፊክስ ዋጋ ዓይነትን፣ ለማስቀመጥ የተወሰኑ የመለያ መግለጫዎችን ለመራቅ ወሳክ የሆነ ማውጣትን፣ `ip6.arpa.` ምንም ሀብት ሳይስጥ ሁለት-አቅጣጫ ኢንኮዲንግና ዲኮዲንግን፣ እንዲሁም ስቴትሌስ የፊት-አቅጣጫ ማረጋገጫና የተገላቢጦሽ DNS የአህጉር ስም ኢንኮዲንግና ዲኮዲንግን ያቀርባል።

`std` በነባሪ ሲዘጋም፣ በ `no_std` እና `alloc` አካባቢ ውስጥ ጠቀም ይቻላል። ዋናው ኢንኮዲንግና ዲኮዲንግ ሪጉላር ኤክስፕረሽን ወይም የሴሪያላይዜሽን ፍሬምወርክን አይጠቀምም፤ ሁሉም ሃሽዎች [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md)ን ይጠቀማሉ።

## አጠቃቀም

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // ከአድራሻው /64 ፕሬፊክስን በመገንባት የአህጉር ቢቶችን ዜሮ ማድረግ።
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("ሕጋዊ IPv6 አድራሻ"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("ሕጋዊ ኔትወርክ ስፋት")
  );

  // ለማስቀመጥ ያልተወሰኑ የመለያ መግለጫዎችን ወሳኝ በሆነ መልኩ ማውጣት።
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // በስታክ ቡፈር ላይ የ ip6.arpa. ሁለት-አቅጣጫ ኢንኮዲንግና ዲኮዲንግ ማከናወን።
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // ስቴትሌስ የፊት-አቅጣጫና የተገላቢጦሽ የአህጉር ስሞችን በሁለቱም አቅጣጫ መለዋወጥ።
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

## የመሳሪያዎች መግለጫ

### Prefix64

ቢግ-ኢንዲያን የአውታረ መረብ ፕሬፊክስ ባይቶችን ይቀምጣል፤ ግንባታ፣ መካተት መወሰን እና አድራሻዎችን መያያዝ ይደግፋል።

- `from_octets`፦ ከቢግ-ኢንዲያን የባይቶች ስብስብ `/64` ፕሬፊክስን ይገነባል።
- `from_ipv6`፦ ከአድራሻው የከፍተኛዎቹን 64 ቢቶች ይወስዳል እና የአህጉር ቢቶችን ያጥራል።
- `octets`፦ የፕሬፊክሱን የባይቶች ስብስብ ይመልሳል።
- `network`፦ የአህጉር ቢቶቹ ዜሮ የሆኑበትን የኔትወርክ መሠረት አድራሻ ይመልሳል።
- `contains`፦ አንድ አድራሻ በአሁኑ `/64` ፕሬፊክስ ውስጥ የሚካተት መሆኑን ይወስናል።
- `compose`፦ ፕሬፊክሱን ከመለያ መግለጫው ጋር አዋህዶ ሙሉ የ IPv6 አድራሻ ይፈጥራል።

### ለማስቀመጥ የተወሰኑ መለያዎችን መራቅና ማውጣት

- `is_reserved_iid`፦ የሶት-ኔት ራውተር አንድነት `0`፣ የነባሪ ጌትዌይ `1`፣ የታችኛዎቹ ቢቶች ሁሉ ዜሮ፣ የ RFC 5453 የተወሰኑ ክፍሎች፣ የ RFC 2526 የሶት-ኔት አንድነት ክፍሎች እና የ IANA የኢተርኔት EUI-64 የተወሰኑ ክፍሎችን ያመለክታል።
- `derive_iid`፦ የዶሜይን ቁጥርን ከአልጀብራ ጋር በማዋሃድ፣ በ `ihash::hash64` አማካይነት ለማስቀመጥ ያልተወሰኑ የመለያ መግለጫዎችን ወሳኝ በሆነ መልኩ ያውጣል።
- `iid_from_seed`፦ ማንኛውንም ሲድ ወሳኝ በሆነ መልኩ ወደ ለማስቀመጥ ያልተወሰነ የመለያ መግለጫ ይለውጠዋል።

### ip6.arpa. የተገላቢጦሽ ዶሜይን

- `IP6_ARPA_MAX_LEN`፦ መደበኛውን በትናንሽ ፊደላት የተጻፈ `ip6.arpa.` የተገላቢጦሽ ዶሜይን የሚወስነው ቋሚ የባይቶች ርዝመት።
- `encode_ip6_arpa`፦ በጥሪው አካል የተሰጠውን የስታክ ቡፈር ውስጥ በትናንሽ ፊደላት የተገለበጡ ግማሽ-ባይቶችን እና `.ip6.arpa.` ማብቂያን ይጽፋል፤ ምንም የሂፕ ማስገባት አይኖርም።
- `decode_ip6_arpa`፦ `ip6.arpa` ዶሜይንን በትናንሽና በትላልቅ ፊደላት ልዩነት ሳይገድብ ይተነትናል፤ አንድ የመጨረሻ ነጥብ ያለውንም ያለውንም ይቀበላል፤ ሕገ-ወጥ ፊደላትን፣ መደበኛ ያልሆነ የግማሽ-ባይቶች ብዛትን እና የተሳሳተ ማብቂያን ያስወግዳል።

### ስቴትሌስ የአህጉር ስም ኢንኮዲንግና ዲኮዲንግ

`v6-<16 ቢት ትናንሽ ሄክሳ>.<host_label>.v6.<root_base>` ቅርጽን ይጠቀማል።

- `encode_fcrdns`፦ የምልክቶቹንና የመሠረት ዶሜይኑን ዶሜይን መደበኛ ፊደላት፣ ባዶ አለመሆን እና ርዝመት መግባቶችን ይፈትሻል፤ ወደ ትናንሽ ፊደላት ካደረገ በኋላ የአህጉር ስሙን ይመልሳል።
- `decode_fcrdns`፦ የአህጉር ስሙን በትናንሽና በትላልቅ ፊደላት ልዩነት ሳይገድብ ይተነትናል፣ አንድ የመጨረሻ ነጥብንም ይቀበላል፤ መሠረት ዶሜይኑንና ምልክቶቹን ካረጋገጠ በኋላ የትናንሽ ፊደላት የአህጉር ምልክትን እና የመለያ መግለጫውን ይመልሳል።
