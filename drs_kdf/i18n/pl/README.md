# drs_kdf

Biblioteka haszowania haseł odpornego na ataki pamięciowe, oparta na mieszanej strukturze grafu głębokościowo-odpornego z odwróceniem bitów, wykorzystująca dwuwymiarową funkcję rundy BlaMka oraz binarny wynik o stałej długości z solą, z bezpiecznym przyspieszeniem wektorowym międzyplatformowym przez [fearless_simd](https://crates.io/crates/fearless_simd).

## Funkcje

- Jednowątkowy deterministyczny graf pamięciowy: pierwsza runda wykorzystuje wyłącznie krawędzie grafu głębokościowo-odpornego i odwrócenia bitów niezależne od danych, aby uniknąć kanałów pobocznych opartych na czasie w współdzielonych pamięciach podręcznych między najemcami.
- Kompromis w odporności na dedykowany sprzęt: domyślny tryb mieszany wprowadza w kolejnych rundach dostęp do pamięci zależny od danych; opcjonalnie dostępny jest tryb całkowicie niezależny od danych we wszystkich rundach.
- Kodowanie binarne o stałej długości: stały wynik 49 bajtów, kolejno: numer wersji, losowa sól i suma kontrolna.
- Ponowne wykorzystanie i automatyczne czyszczenie: udostępnia generyczny bufor obszaru roboczego, czyszczony słowo po słowie po opuszczeniu zakresu działania lub przy jawnym wywołaniu.
- Weryfikacja w stałym czasie: nieznany numer wersji jest natychmiast odrzucany, a porównanie sumy kontrolnej wykorzystuje kumulację XOR bajt po bajcie.

## Układ wyjścia

- Przesunięcie 0: bajt wersji, mapujący liczbę bloków zdefiniowaną w czasie kompilacji oraz tryb rund.
- Przesunięcie 1–17: losowa sól generowana przez bezpieczne źródło losowości systemu operacyjnego.
- Przesunięcie 17–49: pochodna suma kontrolna wyodrębniona z hasza o zmiennej długości opartego na [blake2](https://crates.io/crates/blake2).

## Tryby parametrów

- `VER_V1`: domyślny tryb mieszany, 4 MiB pamięci, trzy iteracje.
- `VER_V2`: tryb mieszany o wysokiej wrażliwości, 16 MiB pamięci, trzy iteracje.
- `VER_V1_IMHF`: tryb całkowicie niezależny od danych we wszystkich rundach, 4 MiB pamięci, trzy iteracje.

## Przykład użycia

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Obliczanie hasha przy użyciu domyślnego trybu i systemowej losowej soli
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Użycie trybu całkowicie niezależnego od danych we wszystkich rundach
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Ponowne wykorzystanie bufora obszaru roboczego z automatycznym czyszczeniem do obliczania hasha i weryfikacji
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

## Opis interfejsu

- `hash`: generuje hasło o stałej długości przy użyciu domyślnego trybu i losowej soli.
- `hash_with_ver`: generuje hasło z określoną wersją i trybem oraz losową solą.
- `hash_with_ver_salt`: generuje deterministyczny wynik z określoną wersją, trybem i zewnętrzną solą.
- `hash_with_scratch`: oblicza hasz, ponownie wykorzystując bufor obszaru roboczego przekazany przez wywołującego.
- `verify`: weryfikuje hasło i zakodowany hasz w stałym czasie; w przypadku nieznanej wersji zwraca wartość fałszywą.
- `verify_with_scratch`: wykonuje weryfikację w stałym czasie, ponownie wykorzystując bufor obszaru roboczego; w przypadku niezgodności trybu zwraca wartość fałszywą.
- `needs_rehash`: zwraca wartość prawdziwą, gdy zakodowana wersja nie jest zgodna z docelowym trybem lub jest nieznana.
- `Scratch`: generyczna macierz pamięci, obsługująca ponowne wykorzystanie, jawne czyszczenie oraz automatyczne czyszczenie podczas destrukcji.
