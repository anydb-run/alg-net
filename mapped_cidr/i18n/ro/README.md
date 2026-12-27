# Potrivirea segmentelor de rețea pentru adresele cu stivă duală

`CidrNet` plasează adresele IPv4 mapate la IPv6 și adresele IPv4 native în aceeași familie de adrese pentru comparație. La construire se elimină biții de gazdă; la verificările repetate este suficientă normalizarea adresei și compararea măștii. Nici analiza, nici interogarea nu alocă memorie.

## Utilizare

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Utilizați `parse` pentru a citi un segment de rețea cu lungimea prefixului sau `new` pentru a transmite adresa și lungimea prefixului. Lungimea prefixului adresei mapate, scăzută cu 96, trebuie să se încadreze în intervalul IPv4; altfel, construcția eșuează. `network` și `prefix` returnează rezultate normalizate.

`contains` normalizează mai întâi adresa de verificat, apoi compară segmentele de rețea din aceeași familie. Prin urmare, nici segmentul de rețea implicit IPv6 nativ nu include adresele mapate. Câmpurile de protocol care necesită păstrarea familiei de adrese originale trebuie salvate separat, cu valoarea lor inițială.
