# Correspondencia de bloques de rede para enderezos de dobre pila

`CidrNet` compara os enderezos IPv4 mapeados como IPv6 cos enderezos IPv4 nativos dentro da mesma familia de enderezos. Na construción, limpanse os bits do host; nas comprobacións repetidas, só se normaliza o enderezo e compárase a máscara. O parseo e as consultas non asignan memoria.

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

Use `parse` para ler un bloque de rede cunha lonxitude de prefixo, ou ben use `new` pasando o enderezo e a lonxitude do prefixo. A lonxitude do prefixo dun enderezo mapeado menos 96 debe caer dentro do rango IPv4; en caso contrario, a construción fallará. `network` e `prefix` devolven resultados normalizados.

`contains` normaliza primeiro o enderezo a comprobar e despois o compara co bloque da mesma familia. Polo tanto, o bloque por defecto dos enderezos IPv6 nativos tampouco contén enderezos mapeados. Os campos de protocolo que precisen conservar a familia de enderezos orixinal deben gardarse por separado cos seus valores orixinais.
