# drs_kdf

Biblioteca de hashing de senhas com dificuldade de memória baseada em estrutura de grafo híbrida de robustez de profundidade e inversão de bits, que emprega a função de rodada BlaMka bidimensional com saída binária de comprimento fixo com sal, e oferece aceleração vetorial segura e multiplataforma por meio do [fearless_simd](https://crates.io/crates/fearless_simd).

## Recursos

- Grafo de memória determinístico em thread único: a primeira rodada utiliza arestas de grafo de robustez de profundidade e inversão de bits puramente independentes de dados, evitando canais laterais de temporização em caches compartilhados entre múltiplos locatários.
- Compromisso contra hardware dedicado: a configuração híbrida padrão introduz acessos à memória dependentes de dados nas rodadas subsequentes, com opção de configuração totalmente independente de dados em todas as rodadas.
- Codificação binária de comprimento fixo: saída fixa de 49 bytes, na ordem: número da versão, sal aleatório e resumo de verificação.
- Reutilização e limpeza automática: fornece um buffer de área de trabalho genérico, com limpeza volátil palavra a palavra ao sair do escopo ou mediante chamada explícita.
- Verificação em tempo constante: números de versão desconhecidos são rejeitados diretamente, e a comparação do resumo emprega acumulação de XOR byte a byte.

## Layout da saída

- Deslocamento 0: byte da versão, que mapeia o número de blocos em tempo de compilação e a configuração das rodadas.
- Deslocamento 1 a 17: sal aleatório, gerado por uma fonte segura de aleatoriedade do sistema operacional.
- Deslocamento 17 a 49: resumo de verificação derivado, extraído de um hash de saída variável baseado no [blake2](https://crates.io/crates/blake2).

## Configurações de parâmetros

- `VER_V1`: configuração híbrida padrão, 4 MiB de memória, três iterações.
- `VER_V2`: configuração híbrida de alta sensibilidade, 16 MiB de memória, três iterações.
- `VER_V1_IMHF`: configuração totalmente independente de dados em todas as rodadas, 4 MiB de memória, três iterações.

## Demonstração de uso

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Calcular o hash usando a configuração padrão e um sal aleatório do sistema
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Usar a configuração totalmente independente de dados em todas as rodadas
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Reutilizar o buffer de área de trabalho com limpeza automática para executar o hash e a verificação
  let salt = [7u8; SALT_LEN];
  let mut scratch = Scratch::<4096>::new();
  let reused = hash_with_scratch(password, VER_V1, salt, &mut scratch)?;
  assert!(verify_with_scratch(password, &reused, &mut scratch));
  scratch.zeroize();

  println!(
    "ver={} len={} verify={} rehash_to_v2={}",
    encoded[0],
    encoded.len(),
    verify(password, &encoded),
    needs_rehash(&encoded, VER_V2),
  );
  Ok(())
}
```

## Descrição das interfaces

- `hash`: gera um hash de senha de comprimento fixo usando a configuração padrão e um sal aleatório.
- `hash_with_ver`: especifica a configuração de versão e gera um sal aleatório.
- `hash_with_ver_salt`: especifica a configuração de versão e um valor de sal externo, produzindo um resultado determinístico.
- `hash_with_scratch`: calcula o hash reutilizando o buffer de área de trabalho mantido pelo chamador.
- `verify`: verifica a senha e o hash codificado em tempo constante; versões desconhecidas retornam falso.
- `verify_with_scratch`: executa a verificação em tempo constante reutilizando o buffer de área de trabalho; configurações incompatíveis retornam falso.
- `needs_rehash`: retorna verdadeiro quando a versão codificada não corresponde à configuração de destino ou é desconhecida.
- `Scratch`: matriz de memória genérica que suporta reutilização, limpeza explícita e limpeza automática na destruição.
