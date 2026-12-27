# Coincidencia de rangos de red para direcciones de doble pila

`CidrNet` compara en la misma familia de direcciones las direcciones IPv4 mapeadas a IPv6 y las direcciones IPv4 nativas. Durante la construcción se eliminan los bits de host; en las comprobaciones posteriores, solo es necesario normalizar las direcciones y comparar las máscaras. Ni el análisis ni las consultas asignan memoria.

## Uso

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Utilice `parse` para leer un rango de red con su longitud de prefijo, o `new` pasando una dirección y su longitud de prefijo. La longitud del prefijo de la dirección mapeada menos 96 debe estar dentro del rango IPv4; de lo contrario, la construcción fallará. `network` y `prefix` devuelven el resultado normalizado.

`contains` primero normaliza la dirección a comprobar y luego la compara con el rango de red de la misma familia. Por tanto, el rango de red predeterminado de IPv6 nativo tampoco incluye las direcciones mapeadas. Los campos del protocolo que deban conservar la familia de direcciones original deben guardar por separado su valor original.
