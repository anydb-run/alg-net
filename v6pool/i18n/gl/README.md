# Poo de prefixos IPv6 /64 e codificación/decodificación sen estado de dominios inversos

`v6pool` ofrece un tipo de valor para prefixos IPv6 `/64`, evitación de identificadores de interface reservados e derivación determinista, codificación/decodificación bidireccional sen asignación de `ip6.arpa.`, así como codificación/decodificación sen estado de nomes de host DNS reversos con confirmación directa.

Aínda cando `std` está desactivado por defecto, pode empregarse en contornas `no_std` con `alloc`. A codificación/decodificación principal non depende de expresións regulares nin de marcos de serialización; a xeración de hashes fágase uniformemente mediante [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Uso

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Constrúe un prefixo /64 a partir dunha dirección e pon a cero os bits de host.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Dirección IPv6 válida"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Segmento de rede válido")
  );

  // Deriva de forma determinista un identificador de interface non reservado.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Executa a codificación/decodificación bidireccional de ip6.arpa. nun búfer de pila.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Conversión bidireccional sen estado entre nomes de host directos e reversos.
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

## Descrición das interfaces

### Prefix64

Garda os bytes do prefixo de rede en orde big-endian e permite construír, comprobar a inclusión e compoñer enderezos.

- `from_octets`: constrúe un prefixo `/64` a partir dunha matriz de bytes en orde big-endian.
- `from_ipv6`: recorta os 64 bits superiores da dirección e aplica unha máscara aos bits de host.
- `octets`: devolve a matriz de bytes do prefixo.
- `network`: devolve a dirección base do segmento de rede cos bits de host a cero.
- `contains`: comprueba se unha dirección pertence ao prefixo `/64` actual.
- `compose`: combina o prefixo cun identificador de interface para xerar unha dirección IPv6 completa.

### Evitación e derivación de identificadores reservados

- `is_reserved_iid`: marca o anycast do enrutador de subrede `0`, a pasarela por defecto `1`, os bits inferiores todos a cero, os bandos reservados de RFC 5453, os bandos de anycast de subrede de RFC 2526 e os bandos reservados de EUI-64 de Ethernet da IANA.
- `derive_iid`: combina o número de dominio coa xeración e deriva de forma determinista, mediante `ihash::hash64`, un identificador de interface non reservado.
- `iid_from_seed`: mapea de forma determinista calquera semente a un identificador de interface non reservado.

### Dominio inverso ip6.arpa.

- `IP6_ARPA_MAX_LEN`: lonxitude fixa en bytes do dominio inverso estándar en minúsculas `ip6.arpa.`.
- `encode_ip6_arpa`: escribe nun búfer de pila proporcionado polo chamador os semibytes invertidos en minúsculas e o sufixo `.ip6.arpa.`, sen asignación no montón.
- `decode_ip6_arpa`: analiza de forma insensible a maiúsculas e minúsculas un dominio `ip6.arpa`, permite a presenza ou ausencia dun punto final e rexeita caracteres non válidos, un número non estándar de semibytes ou sufixos incorrectos.

### Codificación/decodificación sen estado de nomes de host

Empregase o formato `v6-<16 cifras hexadecimais en minúsculas>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: comprueba que as etiquetas e o dominio raíz cumplan os caracteres válidos segundo as normas de nomes de dominio, que non estean baleiros e que cumpran as restricións de lonxitude; normalízase a minúsculas e devólvese o nome de host.
- `decode_fcrdns`: analiza o nome de host de forma insensible a maiúsculas e minúsculas e permite un punto final opcional; tras comprobar o dominio raíz e as etiquetas, devolve a etiqueta do host en minúsculas e o identificador de interface.
