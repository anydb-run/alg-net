# drs_kdf

Knihovna pro hashování hesel s paměťovou obtížností založená na smíšené robustní hloubce a grafu s obrácenými bity, využívající dvourozměrnou BlaMkovu kolovou funkci a binární výstup pevné délky se solí, přičemž prostřednictvím [fearless_simd](https://crates.io/crates/fearless_simd) poskytuje bezpečné vektorové zrychlení napříč platformami.

## Vlastnosti

- Deterministický paměťový graf pro jedno vlákno: první kolo používá čistě datově nezávislé hrany robustního hloubkového a bitově obráceného grafu, čímž se eliminují časové postranní kanály způsobené sdílenou mezipamětí mezi více klienty.
- Kompromis vůči specializovanému hardwaru: výchozí smíšený režim zavádí v následujících kolech paměťové přístupy závislé na datech; volitelně lze použít režim, v němž jsou všechna kola čistě datově nezávislá.
- Binární kódování pevné délky: výstup má pevných 49 bajtů, které postupně obsahují verzi, náhodnou sůl a kontrolní souhrn.
- Opětovné použití a automatické vynulování: poskytuje obecnou vyrovnávací paměť pro pracovní prostor, která se při opuštění rozsahu nebo explicitním volání vynuluje po slovech.
- Kontrola v konstantním čase: neznámá verze je okamžitě odmítnuta a porovnání souhrnu se provádí kumulativním XOR po bajtech.

## Rozložení výstupu

- Ofset 0: bajt verze, který mapuje počet bloků v době kompilace a režim kol.
- Ofsety 1 až 17: náhodná sůl generovaná bezpečným zdrojem náhodných dat operačního systému.
- Ofsety 17 až 49: odvozený kontrolní souhrn extrahovaný pomocí hashovací funkce s proměnným výstupem [blake2](https://crates.io/crates/blake2).

## Režimy parametrů

- `VER_V1`: výchozí smíšený režim, 4 MiB paměti, tři iterace.
- `VER_V2`: vysoce citlivý smíšený režim, 16 MiB paměti, tři iterace.
- `VER_V1_IMHF`: režim s čistě datově nezávislými koly, 4 MiB paměti, tři iterace.

## Ukázka použití

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Výpočet hashe pomocí výchozího režimu a systémové náhodné soli
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Použití režimu s čistě datově nezávislými koly
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Opětovné použití a automatické vynulování pracovního prostoru při výpočtu hashe a kontrole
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

## Popis rozhraní

- `hash`: vygeneruje hash hesla pevné délky pomocí výchozího režimu a náhodné soli.
- `hash_with_ver`: vygeneruje hash s určenou verzí a náhodnou solí.
- `hash_with_ver_salt`: vygeneruje deterministický výsledek s určenou verzí a externí solí.
- `hash_with_scratch`: vypočítá hash s opětovným použitím vyrovnávací paměti pracovního prostoru poskytované volajícím.
- `verify`: ověří heslo a zakódovaný hash v konstantním čase; neznámá verze vrací nepravdu.
- `verify_with_scratch`: provede ověření v konstantním čase s opětovným použitím vyrovnávací paměti pracovního prostoru; nesoulad režimů vrací nepravdu.
- `needs_rehash`: vrací pravdu, pokud se zakódovaná verze neshoduje s cílovým režimem nebo je neznámá.
- `Scratch`: obecná paměťová matice podporující opětovné použití, explicitní vynulování a automatické vynulování při destrukci.
