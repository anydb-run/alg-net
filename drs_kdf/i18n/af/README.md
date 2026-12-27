# drs_kdf

'n Geheue-onthoudbare wagwoordhasjingsbibliotheek gebaseer op 'n hibriede diepte-robuuste en bitomkering-graafstruktuur, wat 'n tweedimensionele BlaMka-rondefunksie en 'n binêre uitvoer met vaste lengte en sout gebruik, en veilige vektorversnelling oor verskillende platforms verskaf deur [fearless_simd](https://crates.io/crates/fearless_simd).

## Kenmerke

- Deterministiese enkeldraad-geheuegraaf: die eerste ronde gebruik suiwer data-onafhanklike diepte-robuuste en bitomkering-graafkante om tydsbysidekanale deur gedeelde kashoë in multi-tenant-omgewings te vermy.
- Afweging teen spesiale hardeware: die verstek-hibriede modus voeg in latere rondes data-afhanklike geheue-toegang in; 'n opsionele modus met suiwer data-onafhanklike toegang vir alle rondes is beskikbaar.
- Binêre kodering met vaste lengte: die uitvoer is konsekwent 49 grepe, naamlik die weergawenommer, 'n ewekansige sout en 'n kontrolesom.
- Hergebruik en outomatiese uitskakeling: 'n generiese werksruimtebuffer word verskaf wat elke woord vlugtig uitskakel wanneer die werkingsgebied verlaat word of wanneer dit uitdruklik aangeroep word.
- Tydkonstante verifikasie: onbekende weergawenommers word direk geweier, en die sommaties word deur middel van 'n byt-vir-byt-XOR-akkumulasie vergelyk.

## Uitvoerindeling

- Verskuiwing 0: die weergawebyte, wat die aantal kompilasietyd-blokke en rotemodusse koppel.
- Verskuiwing 1 tot 17: die ewekansige sout, gegenereer deur die bedryfstelsel se veilige ewekansige bron.
- Verskuiwing 17 tot 49: die afgeleide kontrolesom, onttrek uit die veranderlike-uitvoer-hasj van [blake2](https://crates.io/crates/blake2).

## Parametermodusse

- `VER_V1`: die verstek-hibriede modus, met 4 MiB geheue en drie iterasierondes.
- `VER_V2`: 'n hoogs sensitiewe hibriede modus, met 16 MiB geheue en drie iterasierondes.
- `VER_V1_IMHF`: 'n modus met suiwer data-onafhanklike toegang vir alle rondes, met 4 MiB geheue en drie iterasierondes.

## Gebruiksdemonstrasie

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Bereken die hasj met die verstekmodus en 'n stelsel-ewekansige sout
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Gebruik die modus met suiwer data-onafhanklike toegang vir alle rondes
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Hergebruik die outomaties uitgevee werksruimtebuffer om die hasj en verifikasie uit te voer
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

## Koppelvlakbeskrywing

- `hash`: genereer 'n wagwoordhasj met vaste lengte deur die verstekmodus en 'n ewekansige sout te gebruik.
- `hash_with_ver`: spesifiseer 'n weergawemodus en genereer 'n ewekansige sout.
- `hash_with_ver_salt`: spesifiseer 'n weergawemodus en 'n eksterne soutwaarde om 'n deterministiese resultaat te lewer.
- `hash_with_scratch`: hergebruik die werksruimtebuffer wat deur die aanroeper besit word om die hasj te bereken.
- `verify`: voer 'n tydkonstante verifikasie van die wagwoord en die gekodeerde hasj uit; 'n onbekende weergawe lewer vals.
- `verify_with_scratch`: hergebruik die werksruimtebuffer om 'n tydkonstante verifikasie uit te voer; 'n modus-mismatch lewer vals.
- `needs_rehash`: lewer waar wanneer die gekodeerde weergawe nie met die teikenmodus ooreenstem nie, of wanneer die weergawe onbekend is.
- `Scratch`: 'n generiese geheuematriks wat hergebruik en uitdruklike uitskakeling ondersteun, en outomaties tydens dekonstruksie uitskakel.
