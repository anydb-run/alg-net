# Pool de prefixe IPv6 /64 și codificare/decodificare fără stare a numelor de domeniu inverse

`v6pool` oferă un tip de valoare pentru prefixe IPv6 `/64`, evitare a identificatorilor de interfață rezervați și derivare deterministă, codificare/decodificare bidirecțională cu alocare zero pentru `ip6.arpa.`, precum și codificare/decodificare fără stare a numelor de gazdă DNS inverse cu confirmare directă.

Chiar și cu `std` dezactivat implicit, poate fi utilizat în medii `no_std` cu `alloc`. Codificarea/decodificarea de bază nu depinde de expresii regulate sau de framework-uri de serializare; pentru hash-uri se utilizează în mod uniform [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Utilizare

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Construiește un prefix /64 dintr-o adresă și setează biții gazdă la zero.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Adresă IPv6 validă"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Subrețea validă")
  );

  // Derivă determinist un identificator de interfață ne rezervat.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Execută codificare/decodificare bidirecțională pentru ip6.arpa. pe un buffer de stivă.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Conversie bidirecțională fără stare între numele de gazdă directe și inverse.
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

## Descrierea interfeței

### Prefix64

Salvează octeții prefixului de rețea în ordine big-endian și permite construirea, verificarea includerii și concatenarea adreselor.

- `from_octets`: Construiește un prefix `/64` dintr-un tablou de octeți în ordine big-endian.
- `from_ipv6`: Extrage primii 64 de biți ai adresei și maschează biții gazdă.
- `octets`: Returnează tabloul de octeți al prefixului.
- `network`: Returnează adresa de bază a subrețelei, cu biții gazdă setați la zero.
- `contains`: Verifică dacă o adresă aparține prefixului `/64` curent.
- `compose`: Combină prefixul cu un identificator de interfață pentru a forma o adresă IPv6 completă.

### Evitarea și derivarea identificatorilor rezervați

- `is_reserved_iid`: Marchează adresa de multicast pentru routerele de subrețea `0`, gateway-ul implicit `1`, secvențele cu toți biții inferiori zero, segmentele rezervate conform RFC 5453, segmentele de multicast de subrețea conform RFC 2526 și segmentele rezervate IANA pentru EUI-64 Ethernet.
- `derive_iid`: Combină un număr de domeniu și o valoare algebrică pentru a deriva determinist, prin `ihash::hash64`, un identificator de interfață ne rezervat.
- `iid_from_seed`: Mapare deterministă a oricărui seed la un identificator de interfață ne rezervat.

### Nume de domeniu inverse ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Lungimea fixă în octeți a numelui de domeniu invers standard, scris cu litere mici, `ip6.arpa.`.
- `encode_ip6_arpa`: Scrie semiocteții inversați cu litere mici și sufixul `.ip6.arpa.` într-un buffer de stivă furnizat de apelant, fără alocare pe heap.
- `decode_ip6_arpa`: Analizează numele de domeniu `ip6.arpa` fără a ține cont de majuscule/minuscule, permițând prezența sau absența unui punct final unic, dar respingând caracterele nevalide, numărul nestandard de semiocteți și sufixele incorecte.

### Codificare/decodificare fără stare a numelor de gazdă

Utilizează formatul `v6-<16 cifre hexazecimale cu litere mici>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Verifică etichetele și numele de domeniu rădăcină pentru respectarea caracterelor valide, non-vuiderie și constrângeri de lungime, apoi normalizează la litere mici și returnează numele de gazdă.
- `decode_fcrdns`: Analizează numele de gazdă fără a ține cont de majuscule/minuscule și permițând un punct final unic, verifică numele de domeniu rădăcină și etichetele, apoi returnează eticheta gazdei cu litere mici și identificatorul de interfață.
