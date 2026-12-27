# drs_kdf

Biblioteca de hashing de contraseñas con dificultad de memoria basada en estructuras de grafo mixto de robustez de profundidad e inversión de bits, que emplea una función de ronda BlaMka bidimensional y produce una salida binaria de longitud fija con sal, además de ofrecer aceleración vectorial segura y multiplataforma a través de [fearless_simd](https://crates.io/crates/fearless_simd).

## Características

- Grafo de memoria determinista de un solo hilo: la primera ronda utiliza aristas de grafo de robustez de profundidad e inversión de bits totalmente independientes de los datos, para evitar canales laterales temporales derivados del uso compartido de cachés entre inquilinos.
- Compromiso frente a hardware especializado: el modo mixto predeterminado introduce accesos a memoria dependientes de los datos en las rondas posteriores, y se puede optar por un modo totalmente independiente de los datos en todas las rondas.
- Codificación binaria de longitud fija: la salida tiene un tamaño fijo de 49 bytes, que corresponden sucesivamente al número de versión, la sal aleatoria y el resumen de verificación.
- Reutilización y borrado automático: proporciona un búfer de trabajo genérico que se borra palabra a palabra de forma volátil al salir del ámbito o mediante una llamada explícita.
- Verificación de tiempo constante: cualquier número de versión desconocido se rechaza directamente y la comparación del resumen se realiza mediante la acumulación de XOR byte a byte.

## Estructura de la salida

- Desplazamiento 0: byte de versión, que mapea el número de bloques en tiempo de compilación y el modo de rondas.
- Desplazamientos 1 a 17: sal aleatoria, generada mediante una fuente segura de aleatoriedad del sistema operativo.
- Desplazamientos 17 a 49: resumen de verificación derivado, extraído mediante el hash de salida variable de [blake2](https://crates.io/crates/blake2).

## Modos de parámetros

- `VER_V1`: modo mixto predeterminado, 4 MiB de memoria y tres rondas de iteración.
- `VER_V2`: modo mixto de alta sensibilidad, 16 MiB de memoria y tres rondas de iteración.
- `VER_V1_IMHF`: modo totalmente independiente de los datos en todas las rondas, 4 MiB de memoria y tres rondas de iteración.

## Ejemplos de uso

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Calcular el hash con el modo predeterminado y una sal aleatoria del sistema
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Usar el modo totalmente independiente de los datos en todas las rondas
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Reutilizar el búfer de trabajo, que se borra automáticamente, para ejecutar el hash y la verificación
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

## Descripción de la interfaz

- `hash`: genera un hash de contraseña de longitud fija utilizando el modo predeterminado y una sal aleatoria.
- `hash_with_ver`: especifica el modo de versión y genera una sal aleatoria.
- `hash_with_ver_salt`: especifica el modo de versión y un valor de sal externo para producir un resultado determinista.
- `hash_with_scratch`: calcula el hash reutilizando un búfer de trabajo proporcionado por el llamador.
- `verify`: verifica la contraseña y el hash codificado en tiempo constante; si la versión es desconocida, devuelve falso.
- `verify_with_scratch`: ejecuta la verificación de tiempo constante reutilizando un búfer de trabajo; si los modos no coinciden, devuelve falso.
- `needs_rehash`: devuelve verdadero si la versión codificada no coincide con el modo de destino o si se trata de una versión desconocida.
- `Scratch`: matriz de memoria genérica que admite la reutilización, el borrado explícito y el borrado automático durante la destrucción.
