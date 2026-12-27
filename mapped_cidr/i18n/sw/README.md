# Ulinganishaji wa sehemu ya mtandao ya anwani za staki mbili

`CidrNet` hulinganisha anwani za IPv4 zilizopangwa kama IPv6 na anwani asili za IPv4 katika familia moja ya anwani. Wakati wa kuunda, biti za mwenyeji hufutwa; katika ukaguzi wa mara kwa mara inatosha kurekebisha anwani na kulinganisha kifuniko. Uchambuzi na utafutaji havitoi kumbukumbu.

## Matumizi

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Tumia `parse` kusoma sehemu ya mtandao yenye urefu wa kiambishi, au tumia `new` kupitisha anwani na urefu wa kiambishi. Urefu wa kiambishi wa anwani iliyopangwa ukipunguzwa 96 lazima uwe ndani ya masafa ya IPv4, vinginevyo uundaji unashindwa. `network` na `prefix` hurudisha matokeo yaliyorekebishwa.

`contains` hurekebisha kwanza anwani inayochunguzwa, kisha hulinganisha sehemu ya mtandao ya familia hiyo hiyo. Kwa hiyo, sehemu ya mtandao ya chaguo-msingi ya IPv6 asili pia haijumuishi anwani iliyopangwa. Sehemu za itifaki zinazohitaji kuhifadhi familia asili ya anwani zinapaswa kuhifadhi thamani asili kando.
