# Pool de prefixos IPv6 /64 e codificação/decodificação sem estado de nomes de domínio reversos

`v6pool` fornece um tipo de valor de prefixo IPv6 `/64`, evitação de identificadores de interface reservados e derivação determinística, codificação/decodificação bidirecional sem alocação para `ip6.arpa.`, além da codificação/decodificação sem estado de nomes de host DNS reversos com confirmação direta.

Mesmo com `std` desativado por padrão, ainda é possível usar em ambientes `no_std` com `alloc`. A codificação/decodificação principal não depende de expressões regulares nem de frameworks de serialização; para hashing, utiliza-se uniformemente o [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Uso

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Constrói um prefixo /64 a partir de um endereço e zera os bits do host.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Endereço IPv6 válido"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Segmento de rede válido")
  );

  // Deriva de forma determinística um identificador de interface não reservado.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Executa a codificação/decodificação bidirecional de ip6.arpa. em um buffer de pilha.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Realiza a ida e volta entre nomes de host diretos e reversos de forma sem estado.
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

## Descrição da interface

### Prefix64

Armazena os bytes do prefixo de rede em ordem big-endian, suportando construção, verificação de inclusão e concatenação de endereços.

- `from_octets`: constrói um prefixo `/64` a partir de um array de bytes em ordem big-endian.
- `from_ipv6`: extrai os 64 bits mais significativos do endereço e mascara os bits do host.
- `octets`: retorna o array de bytes do prefixo.
- `network`: retorna o endereço base do segmento de rede com os bits do host zerados.
- `contains`: verifica se um endereço pertence ao prefixo `/64` atual.
- `compose`: combina o prefixo com um identificador de interface para formar um endereço IPv6 completo.

### Evitação e derivação de identificadores reservados

- `is_reserved_iid`: marca como reservados o endereço de anycast do roteador de sub-rede `0`, o gateway padrão `1`, os valores com todos os bits inferiores zerados, os segmentos reservados pelo RFC 5453, os segmentos de anycast de sub-rede do RFC 2526 e os segmentos reservados pela IANA para EUI-64 em Ethernet.
- `derive_iid`: combina um número de domínio e um valor algébrico para derivar de forma determinística um identificador de interface não reservado por meio de `ihash::hash64`.
- `iid_from_seed`: mapeia de forma determinística qualquer semente para um identificador de interface não reservado.

### Domínio reverso ip6.arpa.

- `IP6_ARPA_MAX_LEN`: comprimento fixo em bytes do domínio reverso padrão em minúsculas `ip6.arpa.`.
- `encode_ip6_arpa`: grava em um buffer de pilha fornecido pelo chamador os nibbles invertidos em minúsculas e o sufixo `.ip6.arpa.`, sem alocação em heap.
- `decode_ip6_arpa`: analisa o domínio `ip6.arpa` de forma insensível a maiúsculas e minúsculas, permitindo um ponto final opcional e rejeitando caracteres inválidos, contagens de nibbles não padronizadas e sufixos incorretos.

### Codificação/decodificação sem estado de nomes de host

Utiliza o formato `v6-<16位小写hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: valida os caracteres permitidos, a não vacuidade e os limites de comprimento dos rótulos e do domínio raiz, normalizando para minúsculas antes de retornar o nome de host.
- `decode_fcrdns`: analisa o nome de host de forma insensível a maiúsculas e minúsculas, permitindo um ponto final opcional; após validar o domínio raiz e os rótulos, retorna o rótulo do host em minúsculas e o identificador de interface.
