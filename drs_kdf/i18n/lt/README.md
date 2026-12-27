# drs_kdf

Atminčiai atspari slaptažodžių maišos biblioteka, grindžiama hibridiniu gilio atsparumo ir bitų apvertimo grafo struktūra, naudojanti dvimačią BlaMka rato funkciją bei fiksuoto ilgio druską turintį dvejetainį išvestį ir per [fearless_simd](https://crates.io/crates/fearless_simd) teikianti platformoms nešiojamą saugų vektorinį spartinimą.

## Savybės

- Vieno gijos deterministinis atminties grafas: pirmajame rate naudojami tik nuo duomenų nepriklausantys gilio atsparumo ir bitų apvertimo grafo briaunų reikalavimai, taip išvengiant kelių nuomininkų bendroje talpykloje kylančių laiko šoninių kanalų.
- Atsparumas specializuotai aparatikai: numatytasis hibridinis režimas tolesniuose ratuose įtraukia nuo duomenų priklausomą atminties prieigą; galima pasirinkti visišką nuo duomenų nepriklausomybę visuose ratuose.
- Fiksuoto ilgio dvejetainis kodavimas: išvestis visada yra 49 baitai – iš eilės versijos numeris, atsitiktinė druska ir patikros santrauka.
- Pakartotinis naudojimas ir automatinis nulinimas: teikiama universali darbo srities talpykla, kuri baigiantis veikimo sričiai arba atlikus aiškų kvietimą po žodžio atlieka prarandamąjį nulinimą.
- Pastovaus laiko patikra: nežinomas versijos numeris atmetamas iš karto, santraukos palyginimas atliekamas baitas po baitu, sumuojant XOR rezultatus.

## Išvesties išdėstymas

- Poslinkis 0: versijos baitas, atitinkantis kompiliacijos metu nustatytą blokų skaičių ir ratų režimą.
- Poslinkiai nuo 1 iki 17: atsitiktinė druska, sugeneruota saugiu operacinės sistemos atsitiktinių skaičių šaltiniu.
- Poslinkiai nuo 17 iki 49: išvestinė patikros santrauka, gauta naudojant [blake2](https://crates.io/crates/blake2) kintamo ilgio maišos funkciją.

## Parametrų režimai

- `VER_V1`: numatytasis hibridinis režimas, 4 MiB atminties, trys iteracijos.
- `VER_V2`: didelio jautrumo hibridinis režimas, 16 MiB atminties, trys iteracijos.
- `VER_V1_IMHF`: visiškai nuo duomenų nepriklausomas režimas visuose ratuose, 4 MiB atminties, trys iteracijos.

## Naudojimo pavyzdys

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Maišą skaičiuoti numatytuoju režimu ir sistemos sugeneruota druska
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Naudoti visiškai nuo duomenų nepriklausomą režimą visuose ratuose
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Pakartotinai naudoti automatiškai nulinamą darbo srities talpyklą maišui skaičiuoti ir patikrai atlikti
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

## Sąsajos aprašymas

- `hash`: sukuria fiksuoto ilgio slaptažodžio maišą numatytuoju režimu ir atsitiktine druska.
- `hash_with_ver`: nurodo versijos režimą ir sugeneruoja atsitiktinę druską.
- `hash_with_ver_salt`: nurodo versijos režimą ir išorinę druskos vertę, grąžina deterministinį rezultatą.
- `hash_with_scratch`: skaičiuoja maišą pakartotinai naudodama kviečiančio kodo turimą darbo srities talpyklą.
- `verify`: pastovaus laiko būdu patikrina slaptažodį ir jį koduojančią maišą; nežinoma versija grąžina klaidingą reikšmę.
- `verify_with_scratch`: pastovaus laiko būdu atlieka patikrą pakartotinai naudodama darbo srities talpyklą; nesutampantys režimai grąžina klaidingą reikšmę.
- `needs_rehash`: grąžina tiesą, kai koduota versija nesutampa su tiksliniu režimu arba yra nežinoma.
- `Scratch`: universali atminties matrica, palaikanti pakartotinį naudojimą, aiškų nulinimą ir automatinį nulinimą destrukcijos metu.
