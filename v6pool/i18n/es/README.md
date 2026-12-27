# IPv6 /64: pool de prefijos y codificación/decodificación sin estado de dominios inversos

`v6pool` proporciona un tipo de valor de prefijo IPv6 `/64`, evitación de identificadores de interfaz reservados y derivación determinista, codificación/decodificación bidireccional sin asignación de `ip6.arpa.`, así como codificación/decodificación sin estado de nombres de host DNS inversos con confirmación directa.

Aunque `std` está desactivado por defecto, sigue siendo usable en entornos `no_std` con `alloc`. La codificación/decodificación principal no depende de expresiones regulares ni de marcos de serialización; para el hashing se usa de forma unificada [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Uso

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Construir un prefijo /64 a partir de una dirección y poner a cero los bits de host.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("dirección IPv6 válida"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("red válida")
  );

  // Derivar de forma determinista un identificador de interfaz no reservado.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Ejecutar la codificación/decodificación bidireccional de ip6.arpa. en un búfer de pila.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Recorrido bidireccional sin estado entre nombres de host directos e inversos.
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

## Descripción de la interfaz

### Prefix64

Guarda los bytes del prefijo de red en orden big-endian y permite construirlo, comprobar su inclusión y concatenar direcciones.

- `from_octets`: construye un prefijo `/64` a partir de un array de bytes en orden big-endian.
- `from_ipv6`: extrae los 64 bits superiores de la dirección y enmascara los bits de host.
- `octets`: devuelve el array de bytes del prefijo.
- `network`: devuelve la dirección base de la red con los bits de host puestos a cero.
- `contains`: comprueba si una dirección pertenece al prefijo `/64` actual.
- `compose`: combina el prefijo y un identificador de interfaz para generar una dirección IPv6 completa.

### Evitación y derivación de identificadores reservados

- `is_reserved_iid`: marca los identificadores reservados: el anycast de enrutador de subred `0`, la puerta de enlace por defecto `1`, los valores con todos los bits inferiores a cero, los bloques reservados por RFC 5453, los bloques de anycast de subred de RFC 2526 y los bloques reservados por IANA para EUI-64 en Ethernet.
- `derive_iid`: combina un número de dominio y un valor algebraico para derivar de forma determinista, mediante `ihash::hash64`, un identificador de interfaz no reservado.
- `iid_from_seed`: mapea de forma determinista cualquier semilla a un identificador de interfaz no reservado.

### Dominio inverso ip6.arpa.

- `IP6_ARPA_MAX_LEN`: longitud fija en bytes del dominio inverso estándar en minúsculas `ip6.arpa.`.
- `encode_ip6_arpa`: escribe en un búfer de pila proporcionado por el llamador los semibytes invertidos en minúsculas y el sufijo `.ip6.arpa.`, sin asignaciones en el montón.
- `decode_ip6_arpa`: analiza de forma insensible a mayúsculas y minúsculas un dominio `ip6.arpa`, permite un punto final opcional y rechaza caracteres no válidos, números incorrectos de semibytes y sufijos no conformes.

### Codificación/decodificación sin estado de nombres de host

Utiliza el formato `v6-<16位小写hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: comprueba que las etiquetas y el dominio raíz respeten los caracteres permitidos en los nombres de dominio, que no estén vacíos y cumplan las restricciones de longitud; normaliza a minúsculas y devuelve el nombre de host.
- `decode_fcrdns`: analiza de forma insensible a mayúsculas y minúsculas un nombre de host y permite un punto final opcional; tras comprobar el dominio raíz y las etiquetas, devuelve la etiqueta del host en minúsculas y el identificador de interfaz.
