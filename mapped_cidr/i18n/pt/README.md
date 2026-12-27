# Correspondência de sub-redes para endereços de pilha dupla

O `CidrNet` coloca endereços IPv4 mapeados para IPv6 e endereços IPv4 nativos na mesma família de endereços para comparação. Durante a construção, os bits do host são zerados; em verificações subsequentes, basta normalizar o endereço e comparar a máscara. Nem a análise nem as consultas alocam memória.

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

Use `parse` para ler uma sub-rede com seu comprimento de prefixo, ou `new` para passar um endereço e um comprimento de prefixo. O comprimento do prefixo do endereço mapeado, subtraído de 96, deve estar dentro do intervalo IPv4; caso contrário, a construção falha. `network` e `prefix` retornam resultados normalizados.

O `contains` primeiro normaliza o endereço a ser verificado e, em seguida, compara com a sub-rede da mesma família. Por isso, a sub-rede padrão de um IPv6 nativo também não inclui endereços mapeados. Campos de protocolo que precisam preservar a família de endereços original devem ter seus valores originais salvos separadamente.
