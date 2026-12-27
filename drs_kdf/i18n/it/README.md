# drs_kdf

Libreria per l'hashing di password con difficoltà di memoria basata su robustezza di profondità mista e struttura a grafo con inversione di bit, che adotta una funzione a round BlaMka bidimensionale e un output binario a lunghezza fissa con sale, e fornisce accelerazione vettoriale sicura cross-platform tramite [fearless_simd](https://crates.io/crates/fearless_simd).

## Caratteristiche

- Grafo di memoria deterministico a thread singolo: il primo round utilizza archi del grafo con robustezza di profondità e inversione di bit interamente indipendenti dai dati, per evitare canali laterali temporali derivanti dalla condivisione della cache tra più tenant.
- Compromesso contro hardware dedicato: la modalità mista predefinita introduce accessi alla memoria dipendenti dai dati nei round successivi; è disponibile una modalità opzionale interamente indipendente dai dati per tutti i round.
- Codifica binaria a lunghezza fissa: output fisso di 49 byte, nell'ordine: byte di versione, sale casuale e digest di verifica.
- Riutilizzo e azzeramento automatico: fornisce un buffer di lavoro generico che viene azzerato parola per parola in modo volatile all'uscita dallo scope o tramite chiamata esplicita.
- Verifica a tempo costante: le versioni sconosciute vengono rifiutate immediatamente; il confronto del digest avviene tramite accumulazione XOR byte per byte.

## Layout dell'output

- Offset 0: byte di versione, che mappa il numero di blocchi a tempo di compilazione e la modalità dei round.
- Offset da 1 a 17: sale casuale, generato tramite una sorgente di casualità sicura del sistema operativo.
- Offset da 17 a 49: digest di verifica derivato, estratto dall'hash a output variabile di [blake2](https://crates.io/crates/blake2).

## Modalità dei parametri

- `VER_V1`: modalità mista predefinita, 4 MiB di memoria, tre iterazioni.
- `VER_V2`: modalità mista ad alta sensibilità, 16 MiB di memoria, tre iterazioni.
- `VER_V1_IMHF`: modalità interamente indipendente dai dati per tutti i round, 4 MiB di memoria, tre iterazioni.

## Esempio d'uso

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Calcola l'hash utilizzando la modalità predefinita e un sale casuale di sistema
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Utilizza la modalità interamente indipendente dai dati per tutti i round
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Esegue l'hash e la verifica riutilizzando un buffer di lavoro che si azzera automaticamente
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

## Descrizione delle interfacce

- `hash`: genera un hash di password a lunghezza fissa utilizzando la modalità predefinita e un sale casuale.
- `hash_with_ver`: specifica la modalità di versione e genera un sale casuale.
- `hash_with_ver_salt`: specifica la modalità di versione e un valore di sale esterno, producendo un risultato deterministico.
- `hash_with_scratch`: calcola l'hash riutilizzando un buffer di lavoro fornito dal chiamante.
- `verify`: esegue una verifica a tempo costante tra la password e l'hash codificato; per le versioni sconosciute restituisce falso.
- `verify_with_scratch`: esegue una verifica a tempo costante riutilizzando un buffer di lavoro; restituisce falso se le modalità non corrispondono.
- `needs_rehash`: restituisce vero se la versione codificata non corrisponde alla modalità target o se la versione è sconosciuta.
- `Scratch`: matrice di memoria generica che supporta il riutilizzo, l'azzeramento esplicito e l'azzeramento automatico al momento della distruzione.
