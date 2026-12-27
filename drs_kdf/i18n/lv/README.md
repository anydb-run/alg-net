# drs_kdf

Atmiņas sarežģītības paroles hashešanas bibliotēka ar hibrīda dziļuma robustuma un bitu apgriezto grafu struktūru; izmanto divdimensionālo BlaMka atkārtošanās funkciju un fiksēta garuma sāļotu bināro izvadi, nodrošinot drošu vektoru paātrinājumu dažādās platformās ar [fearless_simd](https://crates.io/crates/fearless_simd).

## Iespējas

- Viena pavediena deterministisks atmiņas grafs: pirmajā atkārtošanās ciklā tiek izmantoti tikai no datiem neatkarīgi dziļuma robustuma un bitu apgriezto grafu šķautņi, tādējādi novēršot laika slepenos kanālus, ko varētu izmantot vairāku klientu kopīgā kešatmiņā.
- Pretestība pret specializēta aparāta priekšrocībām: noklusējuma hibrīdais režīms turpmākajos atkārtošanās ciklos ievieš no datiem atkarīgu atmiņas piekļuvi, bet ir pieejams arī opcionāls režīms, kurā visi cikli ir pilnībā no datiem neatkarīgi.
- Fiksēta garuma binārā kodēšana: izvede ir 49 baiti secīgā kārtībā — versijas numurs, nejaušais sāls un pārbaudes konts.
- Atkārtota izmantošana un automātiska notīrīšana: tiek nodrošināts vispārīgs darba zonas buferis, kas pēc darbības zonas iziešanas vai pēc skaidras izsaukuma reizes tiek vārdu pa vārdam volātajā režīmā nullejots.
- Konstanta laika pārbaude: nezināms versijas numurs tiek nekavējoties noraidīts, bet kontu salīdzināšanā tiek izmantota katra baita XOR summu uzkrāšana.

## Izvades izkārtojums

- Ofsets 0: versijas baits, kas atbilst kompilācijas laika bloku skaitam un atkārtošanās ciklu režīmam.
- Ofsets no 1 līdz 17: nejaušais sāls, ko ģenerē operētājsistēmas drošais nejaušības avots.
- Ofets no 17 līdz 49: atvasinātais pārbaudes konts, kas iegūts, izmantojot [blake2](https://crates.io/crates/blake2) mainīga garuma hasha izvadi.

## Parametru režīmi

- `VER_V1`: noklusējuma hibrīdais režīms ar 4 MiB atmiņas un trim atkārtošanās cikliem.
- `VER_V2`: augstas jutības hibrīdais režīms ar 16 MiB atmiņas un trim atkārtošanās cikliem.
- `VER_V1_IMHF`: pilnībā no datiem neatkarīgs režīms visiem atkārtošanās cikliem ar 4 MiB atmiņas un trim atkārtošanās cikliem.

## Lietošanas piemērs

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Aprēķināt hashu, izmantojot noklusējuma režīmu un sistēmas ģenerētu nejaušo sāli
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Izmantot pilnībā no datiem neatkarīgu režīmu visiem atkārtošanās cikliem
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Atkārtoti izmantot automātiski notīrāmu darba zonas buferi, lai aprēķinātu hashu un veiktu pārbaudi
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

## Saskarnes apraksts

- `hash`: ģenerē fiksēta garuma paroles hashu, izmantojot noklusējuma režīmu un nejaušu sāli.
- `hash_with_ver`: norāda versijas režīmu un ģenerē nejaušu sāli.
- `hash_with_ver_salt`: norāda versijas režīmu un ārēji nodrošinātu sāli, radot deterministisku rezultātu.
- `hash_with_scratch`: aprēķina hashu, izmantojot izsaukēja piederīgo darba zonas buferi.
- `verify`: konstanta laika režīmā pārbauda paroli pret kodēto hashu; nezināma versija atgriež aplami.
- `verify_with_scratch`: izmanto darba zonas buferi konstanta laika pārbaudei; neatbilstošs režīms atgriež aplami.
- `needs_rehash`: atgriež patiesi, ja kodētā versija neatbilst mērķa režīmam vai ir nezināma.
- `Scratch`: vispārīga atmiņas matrica, kas atbalsta atkārtotu izmantošanu, skaidru notīrīšanu un automātisku notīrīšanu destruktora laikā.
