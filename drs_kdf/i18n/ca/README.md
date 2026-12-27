# drs_kdf

Biblioteca de hash de contrasenyes amb dificultat de memòria basada en una estructura de graf robust de profunditat mixta i graf d'inversió de bits; utilitza una funció de roda BlaMka bidimensional i una sortida binària de longitud fixa amb sal, i ofereix acceleració vectorial segura i multiplataforma mitjançant [fearless_simd](https://crates.io/crates/fearless_simd).

## Característiques

- Graf de memòria determinista d'un sol fil: la primera ronda utilitza exclusivament arestes de graf robust de profunditat i graf d'inversió de bits independents de les dades, per evitar canals laterals temporals de la memòria cau compartida entre múltiples llogaters.
- Compromís contra maquinari específic: el mode mixt per defecte introdueix accessos a memòria dependents de les dades en les rondes posteriors; també es pot seleccionar un mode purament independent de les dades per a totes les rondes.
- Codificació binària de longitud fixa: la sortida és de 49 bytes fixos, corresponents successivament a la versió, la sal aleatòria i el resum de verificació.
- Reutilització i esborrat automàtic: proporciona un búfer de treball genèric que es neteja byte a byte de forma volàtil en sortir de l'abast o en fer-ne una crida explícita.
- Verificació de temps constant: les versions desconegudes es rebutgen directament, i la comparació del resum es fa mitjançant una acumulació d'OR exclusiu byte a byte.

## Disposició de la sortida

- Desplaçament 0: byte de versió, que mapeja el nombre de blocs en temps de compilació i el mode de rondes.
- Desplaçaments 1 a 17: sal aleatòria, generada per una font segura d'aleatorietat del sistema operatiu.
- Desplaçaments 17 a 49: resum de verificació derivat, extret d'un hash de sortida variable basat en [blake2](https://crates.io/crates/blake2).

## Modes de paràmetres

- `VER_V1`: mode mixt per defecte, 4 MiB de memòria, tres rondes d'iteració.
- `VER_V2`: mode mixt d'alta sensibilitat, 16 MiB de memòria, tres rondes d'iteració.
- `VER_V1_IMHF`: mode purament independent de les dades per a totes les rondes, 4 MiB de memòria, tres rondes d'iteració.

## Demonstració d'ús

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Calcular el hash amb el mode per defecte i una sal aleatòria del sistema
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Utilitzar el mode purament independent de les dades per a totes les rondes
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Reutilitzar el búfer de treball d'esborrat automàtic per calcular el hash i verificar-lo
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

## Descripció de les interfícies

- `hash`: genera un hash de contrasenya de longitud fixa utilitzant el mode per defecte i una sal aleatòria.
- `hash_with_ver`: especifica el mode de versió i genera una sal aleatòria.
- `hash_with_ver_salt`: especifica el mode de versió i un valor de sal extern per obtenir un resultat determinista.
- `hash_with_scratch`: calcula el hash reutilitzant el búfer de treball que manté qui fa la crida.
- `verify`: verifica la contrasenya i el hash codificat en temps constant; si la versió és desconeguda, retorna fals.
- `verify_with_scratch`: utilitza un búfer de treball reutilitzat per dur a terme la verificació en temps constant; si els modes no coincideixen, retorna fals.
- `needs_rehash`: retorna veritable quan la versió codificada no coincideix amb el mode desitjat o quan la versió és desconeguda.
- `Scratch`: matriu de memòria genèrica que permet la reutilització, l'esborrat explícit i l'esborrat automàtic en la desestructuració.
