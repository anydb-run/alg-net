# drs_kdf

Biblioteca de hash de contrasinais con dificultade de memoria baseada nunha estrutura de grafo mixto de robustez de profundidade e inversión de bits, que emprega unha función de rolda BlaMka bidimensional e unha saída binaria de lonxitude fixa con sal, e ofrece aceleración vectorial segura multiplataforma mediante [fearless_simd](https://crates.io/crates/fearless_simd).

## Características

- Grafo de memoria determinista de un só fío: a primeira rolda emprega aristas de grafo robustas de profundidade e de inversión de bits completamente independentes dos datos, evitando canais laterais temporais no caché compartido entre múltiples inquilinos.
- Compromiso fronte a hardware específico: a configuración mixta predeterminada introduce accesos á memoria dependentes dos datos nas roldas seguintes, coa opción de empregar unha configuración totalmente independente dos datos en todas as roldas.
- Codificación binaria de lonxitude fixa: a saída ten 49 bytes, correspondentes por orde ao número de versión, o sal aleatorio e o resumo de verificación.
- Reutilización e limpeza automática: proporciona un búfer de traballo xenérico que se pona a cero palabra a palabra de forma volátil ao saír do ámbito ou mediante unha chamada explícita.
- Verificación en tempo constante: rexeita directamente os números de versión descoñecidos, e a comparación de resumos emprega a acumulación de XOR por bytes.

## Estrutura da saída

- Desprazamento 0: byte de versión, que mapea o número de bloques en tempo de compilación e a configuración das roldas.
- Desprazamentos 1 a 17: sal aleatorio xerado por unha fonte segura de aleatoriedade do sistema operativo.
- Desprazamentos 17 a 49: resumo de verificación derivado, extraído do hash de saída variable de [blake2](https://crates.io/crates/blake2).

## Configuracións dos parámetros

- `VER_V1`: configuración mixta predeterminada, 4 MiB de memoria, tres iteracións.
- `VER_V2`: configuración mixta de alta sensibilidade, 16 MiB de memoria, tres iteracións.
- `VER_V1_IMHF`: configuración totalmente independente dos datos en todas as roldas, 4 MiB de memoria, tres iteracións.

## Exemplos de uso

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Calcular o hash coa configuración predeterminada e un sal aleatorio do sistema
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Empregar a configuración totalmente independente dos datos en todas as roldas
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Reutilizar o búfer de traballo, que se limpa automaticamente, para calcular o hash e realizar a verificación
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

## Descrición das interfaces

- `hash`: xera un hash de contrasinal de lonxitude fixa coa configuración predeterminada e un sal aleatorio.
- `hash_with_ver`: especifica a versión e a configuración, e xera un sal aleatorio.
- `hash_with_ver_salt`: especifica a versión e a configuración, así como un valor de sal externo, e produce un resultado determinista.
- `hash_with_scratch`: calcula o hash reutilizando o búfer de traballo proporcionado polo chamador.
- `verify`: verifica o contrasinal e o hash codificado en tempo constante; se a versión é descoñecida, devolve falso.
- `verify_with_scratch`: executa a verificación en tempo constante reutilizando o búfer de traballo; se as configuracións non coinciden, devolve falso.
- `needs_rehash`: devolve verdadeiro cando a versión codificada non coincide coa configuración de destino ou cando é descoñecida.
- `Scratch`: matriz de memoria xenérica que permite a reutilización, a limpeza explícita e a limpeza automática ao destruírse.
