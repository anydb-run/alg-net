# drs_kdf

Ett minneskrävande lösenordshashbibliotek baserat på hybrida robusta djup- och bitinverteringsgrafer, med en tvådimensionell BlaMka-rundfunktion och binär utdata med fast längd och salt, samt plattformsoberoende säker vektoracceleration via [fearless_simd](https://crates.io/crates/fearless_simd).

## Funktioner

- Deterministisk minnesgraf för en tråd: den första rundan använder enbart dataoberoende kanter från robusta djup- och bitinverteringsgrafer för att undvika tidssidoskanaler via delad cache mellan hyresgäster.
- Kompromiss mot specialiserad hårdvara: standardläget med blandad strategi introducerar datberoende minnesåtkomst i senare rundor; ett alternativt läge med enbart dataoberoende rundor finns tillgängligt.
- Binär kodning med fast längd: utdata är alltid 49 byte och består i ordning av versionsnummer, slumpmässigt salt och verifieringssumma.
- Återanvändning och automatisk nollning: tillhandahåller en generisk arbetsbuffert som nollas byte för byte vid utträde ur scope eller vid explicit anrop.
- Verifiering i konstant tid: okända versionsnummer avvisas direkt och jämförelsen av summan utförs genom att ackumulera XOR per byte.

## Utdatalayout

- Offset 0: versionsbyte som mappar till antalet block och rundningsläge vid kompileringstid.
- Offset 1–17: slumpmässigt salt, genererat från operativsystemets säkra slumpkälla.
- Offset 17–49: härledd verifieringssumma, extraherad ur [blake2](https://crates.io/crates/blake2):s hash med variabel utdatalängd.

## Parametriska lägen

- `VER_V1`: standardläge med blandad strategi, 4 MiB minne, tre iterativa rundor.
- `VER_V2`: högt känsligt blandat läge, 16 MiB minne, tre iterativa rundor.
- `VER_V1_IMHF`: läge med enbart dataoberoende rundor, 4 MiB minne, tre iterativa rundor.

## Användningsexempel

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Beräkna hash med standardläge och slumpmässigt salt från systemet
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Använd läge med enbart dataoberoende rundor
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Återanvänd en automatiskt nollad arbetsbuffert för hashning och verifiering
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

## Gränssnittsbeskrivning

- `hash`: genererar en lösenordshash med fast längd med standardläge och slumpmässigt salt.
- `hash_with_ver`: genererar en hash med angiven versionsstrategi och slumpmässigt salt.
- `hash_with_ver_salt`: genererar en deterministisk utdata med angiven versionsstrategi och externt salt.
- `hash_with_scratch`: beräknar hash med en arbetsbuffert som anroparen tillhandahåller.
- `verify`：Tidskonstant verifiering av lösenord och kodad hash; okänd version returnerar falskt.
- `verify_with_scratch`：Återanvänder arbetsområdets buffert för tidskonstant verifiering; om säkerhetsnivån inte matchar returneras falskt.
- `needs_rehash`：Returnerar sant om kodningsversionen inte stämmer med målnivån eller är en okänd version.
- `Scratch`：Generisk minnesmatris som stöder återanvändning, explicit nollställning samt automatisk nollställning vid destruktion.
