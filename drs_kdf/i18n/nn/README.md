# drs_kdf

Eit minnekrevjande passordhasjingsbibliotek bygd på ei blanda struktur av djupnerobust og bitinverteringsgraf, som nyttar ein todimensjonal BlaMka-rundefunksjon med fastlengd binær utdata med salt, og som gjennom [fearless_simd](https://crates.io/crates/fearless_simd) gir plattformuavhengig, sikker vektorakselerasjon.

## Funksjonar

- Deterministisk minnegraf for éin tråd: Første runde nyttar reine datauavhengige djupnerobuste og bitinverteringsgrafkantar for å unngå tidssidekanalar i felles hurtigminne i fleirleiar-miljø.
- Avveging mot spesialisert maskinvare: Standardmiksingsnivået innfører dataavhengig minnetilgang i seinare rundar, medan eit nivå med rein datauavhengig tilgang i alle rundar er tilgjengeleg.
- Binær kode med fast lengd: Utdataen er alltid 49 byte, i rekkjefølgje versjonsnummer, tilfeldig salt og kontrollsum.
- Gjenbruk og automatisk nullstilling: Tilbyr ein generell arbeidsbuffer som vert volatilnullstelt byte for byte ved utgang frå omfanget eller ved eksplisitt tilkalling.
- Tidskonstant kontroll: Ukjende versjonsnummer vert avvist direkte, medan samanlikning av kontrollsummen skjer ved byte-for-byte XOR-akkumulering.

## Utdatalayout

- Forflytting 0: Versjonsbyte som kartlegg talet på blokker og rundanivået ved kompilering.
- Forflytting 1 til 17: Tilfeldig salt, generert av ei sikker tilfeldigheitskjelde i operativsystemet.
- Forflytting 17 til 49: Avleidd kontrollsum, henta frå [blake2](https://crates.io/crates/blake2) sin variabelutgangende hasjfunksjon.

## Parameterinnstillingar

- `VER_V1`: Standardmiksingsnivå, 4 MiB minne, tre iterasjonar.
- `VER_V2`: Høgsensitivt miksingsnivå, 16 MiB minne, tre iterasjonar.
- `VER_V1_IMHF`: Nivå med rein datauavhengig tilgang i alle rundar, 4 MiB minne, tre iterasjonar.

## Brukardøme

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Rekn ut hasjen med standardnivå og tilfeldig salt frå systemet
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Bruk nivå med rein datauavhengig tilgang i alle rundar
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Gjenbruk den automatisk nullstilte arbeidsbufferen til å rekne ut hasjen og utføre kontrollen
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

## Grensesnittskildring

- `hash`: Generer ein fastlengd passordhasj ved å bruke standardnivået og tilfeldig salt.
- `hash_with_ver`: Spesifiser versjonsnivå og generer tilfeldig salt.
- `hash_with_ver_salt`: Spesifiser versjonsnivå og ekstern saltverdi for å få ein deterministisk utdata.
- `hash_with_scratch`: Rekn ut hasjen ved å gjenbruke arbeidsbufferen som kallaren held.
- `verify`: Utfør tidskonstant kontroll av passordet og den kodete hasjen; ukjend versjon gir falsk.
- `verify_with_scratch`: Utfør tidskonstant kontroll ved å gjenbruke arbeidsbufferen; om nivået ikkje samsvarar, gir falsk.
- `needs_rehash`: Gjev sant når den kodete versjonen ikkje samsvarar med målnivået eller er ukjend.
- `Scratch`: Generell minnematrise som støttar gjenbruk, eksplisitt nullstilling og automatisk nullstilling ved destruksjon.
