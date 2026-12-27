# Pool de prefixos IPv6 /64 i codificació/decodificació de noms inversos sense estat

`v6pool` ofereix un tipus de valor per a prefixos IPv6 `/64`, evitació d'identificadors d'interfície reservats i derivació determinista, codificació/decodificació bidireccional sense assignació per a `ip6.arpa.`, així com codificació/decodificació de noms d'hoste DNS inversos amb confirmació directa sense estat.

Fins i tot quan `std` està desactivat per defecte, el mòdul es pot utilitzar en entorns `no_std` amb `alloc`. La codificació/decodificació principal no depèn d'expressions regulars ni de marcs de serialització; per a la dispersió, utilitza uniformement [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Ús

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Construeix un prefix /64 a partir d'una adreça i posa a zero els bits d'hoste.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("adreça IPv6 vàlida"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("xarxa vàlida")
  );

  // Deriva deterministament un identificador d'interfície no reservat.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Executa la codificació/decodificació bidireccional d'ip6.arpa. en un búfer d'apilament.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Realitza el recorregut bidireccional sense estat entre noms d'hoste directes i inversos.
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

## Descripció de les interfícies

### Prefix64

Guarda els bytes del prefix de xarxa en ordre big-endian i permet construir-lo, comprovar-ne la inclusió i concatenar-lo amb adreces.

- `from_octets`: construeix un prefix `/64` a partir d'un array de bytes en ordre big-endian.
- `from_ipv6`: talla els 64 bits superiors d'una adreça i en desactiva els bits d'hoste.
- `octets`: retorna l'array de bytes del prefix.
- `network`: retorna l'adreça base de la xarxa amb els bits d'hoste posats a zero.
- `contains`: comprova si una adreça pertany al prefix `/64` actual.
- `compose`: combina el prefix amb un identificador d'interfície per generar una adreça IPv6 completa.

### Evitació i derivació d'identificadors reservats

- `is_reserved_iid`: marca els identificadors reservats: l'anunci de router de subxarxa `0`, la passarel·la per defecte `1`, els valors amb tots els bits baixos a zero, els trams reservats per RFC 5453, els trams d'anunci de subxarxa de RFC 2526 i els trams reservats per IANA per a EUI-64 d'Ethernet.
- `derive_iid`: combina un número de domini i un paràmetre algebric per derivar deterministament, mitjançant `ihash::hash64`, un identificador d'interfície no reservat.
- `iid_from_seed`: mapeja deterministament qualsevol semilla a un identificador d'interfície no reservat.

### Noms inversos ip6.arpa.

- `IP6_ARPA_MAX_LEN`: longitud fixa en bytes del nom de domini invers estàndard en minúscules `ip6.arpa.`.
- `encode_ip6_arpa`: escriu en un búfer d'apilament proporcionat pel cridant els semibytes invertits en minúscules i el sufix `.ip6.arpa.`, sense assignació en heap.
- `decode_ip6_arpa`: analitza de manera insensible a majúscules i minúscules un domini `ip6.arpa`, admetent-lo amb o sense un únic punt final, i rebutja caràcters no vàlids, nombres de semibytes no estàndard i sufixos incorrectes.

### Codificació/decodificació de noms d'hoste sense estat

utilitza el format `v6-<16位小写hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: comprova que les etiquetes i el domini arrel compleixin les restriccions de caràcters vàlids, no siguin buits i respectin les longituds màximes; després de normalitzar-los a minúscules, retorna el nom d'hoste.
- `decode_fcrdns`: analitza de manera insensible a majúscules i minúscules un nom d'hoste i admet un únic punt final; després de comprovar el domini arrel i les etiquetes, retorna l'etiqueta d'hoste en minúscules i l'identificador d'interfície.
