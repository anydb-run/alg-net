# drs_kdf

Et hukommelsesintensivt passordhashbibliotek basert på robust dybde og bitinverterte grafstrukturer, som bruker en todimensjonal BlaMka-rundefunksjon og gir en binær utdata med fast lengde og salt, samt tilbyr plattformuavhengig sikker vektorakselerasjon gjennom [fearless_simd](https://crates.io/crates/fearless_simd).

## Funksjoner

- Deterministisk hukommelsesgraf for én tråd: Første runde bruker rent datauavhengige kanter basert på robust dybde og bitinvertering, for å unngå tidssidekanaler knyttet til delt hurtigbuffer mellom flere leietakere.
- Avveining mot spesialisert maskinvare: Standardblandingsinnstillingen introduserer dataavhengig minnetilgang i senere runder, mens en valgfri innstilling med rent datauavhengige runder kan brukes.
- Binær kode med fast lengde: Utdataen er alltid 49 byte, i rekkefølge versjonsnummer, tilfeldig salt og kontrollsum.
- Gjenbruk og automatisk nulling: Tilbyr en generell arbeidsbuffer som nullstilles byte for byte ved utgang fra omfanget eller ved eksplisitt anrop.
- Tidskonstant kontroll: Ukjent versjonsnummer avvises umiddelbart, og kontrollsummene sammenlignes ved hjelp av bytevis XOR-akkumulering.

## Utdataoppsett

- Forskyvning 0: Versjonsbyte som kartlegger antall blokker og rundinnstillinger under kompilering.
- Forskyvning 1 til 17: Tilfeldig salt generert av operativsystemets sikre tilfeldighetskilde.
- Forskyvning 17 til 49: Avledet kontrollsum, hentet ved hjelp av variabelutdatahashing fra [blake2](https://crates.io/crates/blake2).

## Parameterinnstillinger

- `VER_V1`: Standard blandingsinnstilling, 4 MiB minne, tre iterasjoner.
- `VER_V2`: Høysensitiv blandingsinnstilling, 16 MiB minne, tre iterasjoner.
- `VER_V1_IMHF`: Innstilling med rent datauavhengige runder, 4 MiB minne, tre iterasjoner.

## Brukseksempel

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Beregn hash med standardinnstilling og tilfeldig salt fra systemet
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Bruk innstilling med rent datauavhengige runder
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Gjenbruk den automatisk nullende arbeidsbufferen til å utføre hashing og kontroll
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

## Grensesnittbeskrivelse

- `hash`: Genererer en passordhash med fast lengde ved hjelp av standardinnstillingen og tilfeldig salt.
- `hash_with_ver`: Angir en versjonsinnstilling og genererer tilfeldig salt.
- `hash_with_ver_salt`: Angir en versjonsinnstilling og en ekstern saltverdi, og gir et deterministisk resultat.
- `hash_with_scratch`: Beregner hash ved hjelp av en arbeidsbuffer som holdes av anropende kode.
- `verify`: Utfører tidskonstant kontroll av passordet og den kodede hashen; ukjent versjon returnerer falsk.
- `verify_with_scratch`: Utfører tidskonstant kontroll ved hjelp av en gjenbrukt arbeidsbuffer; feil innstilling returnerer falsk.
- `needs_rehash`: Returnerer sant når den kodede versjonen ikke samsvarer med målinnstillingen, eller når versjonen er ukjent.
- `Scratch`: Generisk minnematriks som støtter gjenbruk, eksplisitt nulling og automatisk nulling ved destruksjon.
