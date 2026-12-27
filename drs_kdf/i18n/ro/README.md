# drs_kdf

O bibliotecă de hashare a parolelor cu dificultate de memorare, bazată pe structuri robuste de profunzime mixtă și grafuri de inversare a biților, care utilizează o funcție de rundă BlaMka bidimensională și produce o ieșire binară de lungime fixă cu sare, oferind accelerare vectorială securizată multiplatformă prin intermediul [fearless_simd](https://crates.io/crates/fearless_simd).

## Caracteristici

- Graf de memorare determinist pe un singur fir: prima rundă folosește muchii de graf robuste la profunzime și de inversare a biților, complet independente de date, pentru a evita canalele laterale de tip cronometraj bazate pe memoria cache partajată între mai mulți chiriași.
- Compromis rezistent la hardware dedicat: setarea mixtă implicită introduce accesări la memorare dependente de date în rundele ulterioare, cu posibilitatea unei setări complet independente de date în toate rundele.
- Codificare binară de lungime fixă: ieșirea are o lungime fixă de 49 de octeți, incluzând succesiv numărul de versiune, sarea aleatorie și rezumatul de verificare.
- Reutilizare și ștergere automată: oferă un buffer generic de lucru, șters cuvânt cu cuvânt la ieșirea din domeniu sau la apelare explicită.
- Verificare în timp constant: versiunile necunoscute sunt respinse direct, iar compararea rezumatului se realizează prin acumularea XOR pe octeți.

## Structura ieșirii

- Offset 0: octetul de versiune, care mapează numărul de blocuri la compilare și setarea rundelor.
- Offset 1–17: sare aleatorie, generată de o sursă securizată de aleatoriu a sistemului de operare.
- Offset 17–49: rezumatul de verificare derivat, extras din hasharea cu ieșire variabilă bazată pe [blake2](https://crates.io/crates/blake2).

## Setări de parametri

- `VER_V1`: setare mixtă implicită, 4 MiB de memorie, trei iterații.
- `VER_V2`: setare mixtă cu sensibilitate ridicată, 16 MiB de memorie, trei iterații.
- `VER_V1_IMHF`: setare complet independentă de date în toate rundele, 4 MiB de memorie, trei iterații.

## Exemplu de utilizare

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Calculează hashul folosind setarea implicită și sarea aleatorie a sistemului
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Folosește setarea complet independentă de date în toate rundele
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Reutilizează bufferul de lucru cu ștergere automată pentru a executa hasharea și verificarea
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

## Descrierea interfeței

- `hash`: generează un hash de parolă de lungime fixă folosind setarea implicită și o sare aleatorie.
- `hash_with_ver`: specifică setarea versiunii și generează o sare aleatorie.
- `hash_with_ver_salt`: specifică setarea versiunii și o valoare de sare externă, returnând un rezultat determinist.
- `hash_with_scratch`: reutilizează bufferul de lucru deținut de apelant pentru a calcula hashul.
- `verify`: verifică parola și hashul codificat în timp constant; returnează fals pentru versiuni necunoscute.
- `verify_with_scratch`: reutilizează bufferul de lucru pentru a executa verificarea în timp constant; returnează fals dacă setările nu corespund.
- `needs_rehash`: returnează adevărat dacă versiunea codificată nu corespunde setării țintă sau dacă versiunea este necunoscută.
- `Scratch`: matrice de memorie generică, care permite reutilizarea, ștergerea explicită și ștergerea automată la distrugere.
