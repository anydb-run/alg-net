# drs_kdf

Knihovna pamäťovo náročného hashovania hesiel založená na kombinácii hĺbkovo robustnej a bitovo invertovanej grafovej štruktúry, využívajúca dvojrozmernú BlaMka kolovú funkciu s pevnodĺžkovým soľovaným binárnym výstupom a poskytujúca medziplatformové bezpečné vektorové zrýchlenie prostredníctvom [fearless_simd](https://crates.io/crates/fearless_simd).

## Funkcie

- Jednolankový deterministický pamäťový graf: prvý kol použije čisto dátumovo nezávislé hrany hĺbkovo robustného a bitovo invertovaného grafu, čím obíde časové bočné kanály zdieľanej pamäte viacerých tenanotov.
- Odolnosť voči špecializovanému hardvéru: predvolaná zmiešaná úroveň zavádza dátumovo závislé prístupy k pamäti v ďalších kolách, voliteľná je plná čisto dátumovo nezávislá úroveň.
- Pevne dĺžkové binárne kódovanie: fixný výstup 49 bajtov, postupne číslo verzie, náhodná soľ a kontrolný digest.
- Opätovné použitie a automatické nulovanie: poskytuje generický pracovný buffr, pri opustení rozsahu alebo explicitnom vyvolaní sa vykoná volatilné nulovanie po pamäťovom slove.
- Kontrola v konštantnom čase: neznáme číslo verzie sa okamžite zamietne, porovnanie digestu používa po-bajtovú XOR akumuláciu.

## Rázvrh výstupu

- Posun 0: bajt verzie, mapuje počet blokov v čase kompilácie a úroveň kolí.
- Posun 1 až 17: náhodná soľ, generovaná bezpečným náhodným zdrojom operačného systému.
- Posun 17 až 49: odvodený kontrolný digest, extrahovaný z premenlivého výstupného hashu založeného na [blake2](https://crates.io/crates/blake2).

## Úrovne parametrov

- `VER_V1`: predvolená zmiešaná úroveň, 4 MiB pamäte, tri koly iterácií.
- `VER_V2`: vysoko citlivá zmiešaná úroveň, 16 MiB pamäte, tri koly iterácií.
- `VER_V1_IMHF`: plná čisto dátumovo nezávislá úroveň, 4 MiB pamäte, tri koly iterácií.

## Ukážka použitia

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Výpočet hashu s predvolanou úrovňou a systémovou náhodnou soľou
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Použitie plnej čisto dátumovo nezávislej úrovne
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Opätovné použitie pracovného buffra s automatickým nulovaním na výpočet hashu a kontrolu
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

## Popis rozhrania

- `hash`: generuje pevnodĺžkový hash hesla s predvolanou úrovňou a náhodnou soľou.
- `hash_with_ver`: určuje úroveň verzie a generuje náhodnú soľ.
- `hash_with_ver_salt`: určuje úroveň verzie a externú soľ, výstup je deterministický.
- `hash_with_scratch`: opätovné použitie pracovného buffra držaného volajúcim na výpočet hashu.
- `verify`: kontrola v konštantnom čase hesla a kódovaného hashu, neznáma verzia vráti fals.
- `verify_with_scratch`: opätovné použitie pracovného buffra na kontrolu v konštantnom čase, nezhoda úrovně vráti fals.
- `needs_rehash`: vráti pravdu, keď kódovaná verzia nezodpovedá cieľovej úrovni alebo ide o neznúmu verziu.
- `Scratch`: generická pamäťová matica, podporuje opätovné použitie, explicitné nulovanie a automatické nulovanie pri deštruktácii.
