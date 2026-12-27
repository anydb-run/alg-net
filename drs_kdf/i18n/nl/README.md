# drs_kdf

Een geheugenintensieve wachtwoordhashbibliotheek gebaseerd op robuuste diepte- en bit-inversiegraafstructuren, met een tweedimensionale BlaMka-rondefunctie en binaire uitvoer met vaste lengte en zout, die via [fearless_simd](https://crates.io/crates/fearless_simd) platformonafhankelijke, veilige vectorversnelling biedt.

## Kenmerken

- Deterministische single-thread geheugengraaf: de eerste ronde maakt gebruik van puur data-onafhankelijke robuuste diepte- en bit-inversiegraafverbindingen om timing-sidechannels via gedeelde caches bij meerdere tenants te vermijden.
- Afweging tegen gespecialiseerde hardware: de standaard gemengde modus introduceert in latere rondes data-afhankelijke geheugentoegang; optioneel kan een modus worden gekozen waarin alle rondes puur data-onafhankelijk zijn.
- Binaire codering met vaste lengte: de uitvoer is vast 49 bytes, achtereenvolgens bestaande uit versienummer, willekeurig zout en controle-samenvatting.
- Hergebruik en automatische wissen: biedt een generieke werkruimtebuffer die bij het verlaten van de scope of bij een expliciete aanroep woord voor woord vluchtig wordt gewist.
- Constante-tijdverificatie: onbekende versienummers worden direct geweigerd; de samenvatting wordt vergeleken door bytes één voor één te xor'en en op te tellen.

## Uitvoerindeling

- Offset 0: versiebyte, die het aantal blokken tijdens het compileren en de rondenmodus toewijst.
- Offset 1 tot 17: willekeurig zout, gegenereerd door een veilige willekeurige bron van het besturingssysteem.
- Offset 17 tot 49: afgeleide controle-samenvatting, geëxtraheerd met behulp van de hash met variabele uitvoer van [blake2](https://crates.io/crates/blake2).

## Parametermodi

- `VER_V1`: standaard gemengde modus, 4 MiB geheugen, drie iteratierondes.
- `VER_V2`: hooggevoelige gemengde modus, 16 MiB geheugen, drie iteratierondes.
- `VER_V1_IMHF`: modus waarin alle rondes puur data-onafhankelijk zijn, 4 MiB geheugen, drie iteratierondes.

## Gebruiksvoorbeeld

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Hash berekenen met de standaardmodus en willekeurig zout van het systeem
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Modus gebruiken waarin alle rondes puur data-onafhankelijk zijn
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Hash en verificatie uitvoeren met hergebruik van een automatisch gewiste werkruimtebuffer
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

## Interfacebeschrijving

- `hash`: genereert een wachtwoordhash met vaste lengte met de standaardmodus en willekeurig zout.
- `hash_with_ver`: genereert een hash met een opgegeven versiemodus en willekeurig zout.
- `hash_with_ver_salt`: genereert een deterministisch resultaat met een opgegeven versiemodus en extern zout.
- `hash_with_scratch`: berekent de hash met hergebruik van een werkruimtebuffer die door de aanroeper wordt beheerd.
- `verify`: voert een constante-tijdverificatie uit van het wachtwoord en de gecodeerde hash; bij een onbekend versienummer wordt `false` geretourneerd.
- `verify_with_scratch`: voert een constante-tijdverificatie uit met hergebruik van een werkruimtebuffer; bij een niet-overeenkomende modus wordt `false` geretourneerd.
- `needs_rehash`: retourneert `true` wanneer de gecodeerde versie niet overeenkomt met de doelmodus of wanneer de versie onbekend is.
- `Scratch`: een generieke geheugenmatrix die hergebruik en expliciet wissen ondersteunt, en bij destructie automatisch wordt gewist.
