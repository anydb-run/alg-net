# Co-fhreagairt raointean-lìn airson seòlaidhean dà-stac

`CidrNet` a’ cur seòlaidhean IPv4 a chaidh a mhapadh gu IPv6 agus seòlaidhean IPv4 thùsail ann an aon ghnè-seòlaidh airson coimeas. Aig àm togail, thèid na bitichean-host a sguabadh às; aig sgrùdadh dùbailte, chan eil feum ach an seòladh a dhèanamh àbhaisteach agus na masgaichean a choimeas. Chan eil cuimhne air a leithid a thoirt seachad rè mìneachaidh no ceistean.

## Cleachdadh

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Faodar `parse` a chleachdadh gus raon-lìn le fad-ro-làimh a leughadh, no faodar seòladh agus fad-ro-làimh a phasgadh a-steach do `new`. Feumaidh fad-ro-làimh an t-seòlaidh mhapta, às dèidh 96 a thoirt air falbh, a bhith taobh a-staigh raon IPv4; air neo, teipidh an togail. Tha `network` agus `prefix` a’ tilleadh toraidhean àbhaisteach.

Tha `contains` a’ dèanamh an seòladh sgrùdaidh àbhaisteach an toiseach, an uair sin a’ coimeas raointean-lìn den aon ghnè-seòlaidh. Mar sin, chan eil raon-lìn àbhaisteach IPv6 thùsail a’ gabhail a-steach seòlaidhean mhapta. Ma tha feum air raointean pròtacail a chumail a’ dearbhadh an gnè-seòlaidh thùsail, feumar an luach tùsail a shàbhaladh fa leth.
