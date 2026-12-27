# drs_kdf

Et hukommelseskrævende hashbibliotek til adgangskoder baseret på en grafstruktur med blandede dybder-robusthed og bitinvertering, der anvender en todimensional BlaMka-rundefunktion og en binær output med fast længde og salt, og som via [fearless_simd](https://crates.io/crates/fearless_simd) tilbyder sikker vektoracceleration på tværs af platforme.

## Funktioner

- Deterministisk hukommelsesgraf i enkelttråd: Første runde anvender udelukkende datauafhængige kanter baseret på dybder-robusthed og bitinvertering for at undgå tidssidekanaler i delte cachelagre mellem flere lejere.
- Modstand mod kompromis med specialhardware: Standardindstillingen introducerer dataafhængig hukommelsestilgang i efterfølgende runder, mens en valgfri indstilling med udelukkende datauafhængige runder kan vælges.
- Binær kodning med fast længde: Outputtet er fast på 49 bytes og består i rækkefølge af en versionskode, et tilfældigt salt og et kontrolsummarium.
- Genbrug og automatisk nulstilling: Der stilles en generisk arbejdsområdebuffer til rådighed, som nulstilles ord for ord, når den forlader sit scope eller ved eksplicit kald.
- Konstanttidskontrol: Ukendte versionskoder afvises direkte, og sammenligningen af summarierne udføres ved bytevis XOR-akkumulering.

## Outputlayout

- Offset 0: Versionsbyte, som kortlægges til antallet af blokke og rundesindstillingen på kompileringsniveau.
- Offset 1 til 17: Tilfældigt salt, genereret af operativsystemets sikre tilfældighedskilde.
- Offset 17 til 49: Afledt kontrolsummarium, udledt via en hash med variabel outputlængde fra [blake2](https://crates.io/crates/blake2).

## Parameterindstillinger

- `VER_V1`: Standardindstillingen med blandede egenskaber, 4 MiB hukommelse, tre iterativerunder.
- `VER_V2`: Højt følsom blanded indstilling, 16 MiB hukommelse, tre iterativerunder.
- `VER_V1_IMHF`: Indstilling med udelukkende datauafhængige runder, 4 MiB hukommelse, tre iterativerunder.

## Brugsdemo

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Beregn hash med standardindstillingen og et systemgenereret tilfældigt salt
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Brug indstillingen med udelukkende datauafhængige runder
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Genbrug en arbejdsområdebuffer med automatisk nulstilling til at beregne hash og udføre kontrol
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

## Grænsefladebeskrivelse

- `hash`: Generer en adgangskodehash med fast længde ved hjælp af standardindstillingen og et tilfældigt salt.
- `hash_with_ver`: Angiv en versionsindstilling, og generer et tilfældigt salt.
- `hash_with_ver_salt`: Angiv en versionsindstilling og en ekstern saltværdi for at få et deterministisk resultat.
- `hash_with_scratch`: Genbrug en arbejdsområdebuffer, som kalderen råder over, til at beregne hashen.
- `verify`: Udfør en konstanttidskontrol af adgangskoden og den kodede hash; ukendte versioner returnerer falsk.
- `verify_with_scratch`: Genbrug en arbejdsområdebuffer til at udføre en konstanttidskontrol; en indstillingsmismatch returnerer falsk.
- `needs_rehash`: Returnerer sandt, når den kodede version ikke svarer til målindstillingen, eller når versionen er ukendt.
- `Scratch`: En generisk hukommelsesmatrix, som understøtter genbrug, eksplicit nulstilling og automatisk nulstilling ved destruktion.
