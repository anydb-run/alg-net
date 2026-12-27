# Nettverksmatchning for dobbeltstabel-adresser

`CidrNet` sammenligner IPv4-adresser som er mappet til IPv6 med opprinnelige IPv4-adresser i samme adressefamilie. Under konstruksjon fjernes vertsdelen, og ved gjentatte kontroller er det bare nødvendig å normalisere adressen og sammenligne masken. Verken analyse eller oppslag allokerer minne.

## Bruk

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Bruk `parse` til å lese et nettverksintervall med prefixlengde, eller bruk `new` og angi adressen og prefixlengden. Prefixlengden for en mappet adresse minus 96 må ligge innenfor IPv4-området; ellers mislykkes konstruksjonen. `network` og `prefix` returnerer normaliserte resultater.

`contains` normaliserer først adressen som skal kontrolleres, og sammenligner deretter med nettverk i samme familie. Dermed omfatter heller ikke standardnettverket for opprinnelig IPv6 mappede adresser. Protokollfelter som skal bevare den opprinnelige adressefamilien, må lagres separat i originalverdien.
