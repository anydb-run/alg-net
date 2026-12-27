# drs_kdf

Hibrid mélység-robusztus és bitfordítási gráfstruktúrára épülő, memóriaigényes jelszóhasító könyvtár, amely kétdimenziós BlaMka körfüggvényt és rögzített hosszúságú, sózott bináris kimenetet használ, a [fearless_simd](https://crates.io/crates/fearless_simd) révén pedig platformfüggetlen, biztonságos vektoros gyorsítást biztosít.

## Jellemzők

- Egyszálas, determinisztikus memóriagráf: az első körben tisztán adattól független mélység-robusztus és bitfordítási gráfélek használatosak, így elkerülhetők a több bérlő által közösen használt gyorsítótár időzítés-alapú mellékkönyvei.
- Ellenállás a szakkészülékek idő–memória kompromisszumaival: az alapértelmezett hibrid üzemmód a későbbi körökben adattól függő memóriahozzáférést vezet be; választható minden körre kiterjedő, tisztán adattól független üzemmód is.
- Rögzített hosszúságú bináris kódolás: a kimenet mindig 49 bájtból áll, sorrendben a verziószámból, a véletlenszerű sóból és az ellenőrző összefoglalásból.
- Újrahasználat és automatikus törlés: általános munkaterületi puffer áll rendelkezésre, amely a hatókör elhagyásakor vagy explicit meghívás esetén bájtónként, illékonyan törlődik.
- Állandó idejű ellenőrzés: az ismeretlen verziószám közvetlenül elutasításra kerül, az összefoglalók összehasonlítása pedig bájtónkénti XOR-akumulációval történik.

## Kimeneti elrendezés

- 0. eltolás: verzió-bájt, amely a fordításkori blokkok számát és a körök üzemmódját jelöli.
- 1–17. eltolás: véletlenszerű só, amelyet az operációs rendszer biztonságos véletlenszám-forrása generál.
- 17–49. eltolás: származtatott ellenőrző összefoglalás, amely a [blake2](https://crates.io/crates/blake2) változó hosszúságú kimenetű hasítójából származik.

## Paraméteres üzemmódok

- `VER_V1`: alapértelmezett hibrid üzemmód, 4 MiB memória, három iterációs kör.
- `VER_V2`: fokozott érzékenységű hibrid üzemmód, 16 MiB memória, három iterációs kör.
- `VER_V1_IMHF`: minden körre kiterjedő, tisztán adattól független üzemmód, 4 MiB memória, három iterációs kör.

## Használati példa

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Hasítási érték számítása alapértelmezett üzemmóddal és rendszeres véletlenszerű sóval
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Hasítási érték számítása minden körre kiterjedő, tisztán adattól független üzemmóddal
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Újrahasznált, automatikusan törlődő munkaterületi pufferrel végzett hasítási és ellenőrzési művelet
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

## Felületi leírás

- `hash`: rögzített hosszúságú jelszóhasítási értéket állít elő alapértelmezett üzemmóddal és véletlenszerű sóval.
- `hash_with_ver`: megadott verziós üzemmóddal állít elő véletlenszerű sót.
- `hash_with_ver_salt`: megadott verziós üzemmódot és külső sóértéket használ, determinisztikus eredményt adva.
- `hash_with_scratch`: a hívó által biztosított munkaterületi pufferrel számítja ki a hasítási értéket.
- `verify`: állandó idejű jelszó- és kódolt hasítási érték-ellenőrzést végez; ismeretlen verzió esetén hamis értéket ad vissza.
- `verify_with_scratch`: a munkaterületi puffer újrahasználatával hajtja végre az állandó idejű ellenőrzést; az üzemmódok egyeztetlensége esetén hamis értéket ad vissza.
- `needs_rehash`: igaz értéket ad vissza, ha a kódolt verzió nem egyezik a célüzemmóddal, vagy ismeretlen verzióról van szó.
- `Scratch`: általános memóriamátrix, amely támogatja az újrahasználatot, az explicit törlést, valamint a destrukció során automatikus törlést.
