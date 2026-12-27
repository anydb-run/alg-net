# drs_kdf

Muistintehokas salasananhashtauskirjasto, joka perustuu sekasyvyyteen ja bitinkäännöskuvioon pohjautuvaan kaavioon, käyttää kaksulotteista BlaMka-iteraatiota ja tuottaa kiinteänmittaisen suolallisen binääritulosteen sekä tarjoaa alustariippumatonta turvallista vektorikiihdytystä [fearless_simd](https://crates.io/crates/fearless_simd) -kirjaston kautta.

## Ominaisuudet

- Yhden säikeen deterministinen muistikuvio: ensimmäisellä kierroksella käytetään puhtaasti datasta riippumattomia, syvyyteen perustuvia ja bitinkäännöskaavioon pohjautuvia reunoja, mikä torjuu useiden asiakkaiden jakaman välimuistin aikaperusteisia sivukanavia.
- Erityislaitteistoon kohdistuvaa hyödyntämistä vastaan: oletusarvoisessa sekasäätimessä myöhemmillä kierroksilla otetaan käyttöön datasta riippuvaa muistinkäyttöä, mutta käytettävissä on myös vaihtoehto, jossa kaikki kierrokset ovat datasta riippumattomia.
- Kiinteänmittainen binäärikoodaus: tulos on aina 49 tavua, jotka ovat järjestyksessä versiotunnus, satunnaissuola ja tarkistussumma.
- Uudelleenkäyttö ja automaattinen nollaaminen: tarjolla on yleinen työtilapuskuri, joka nollataan tavu tavaltaan joko ulottuvuudesta poistuttaessa tai eksplisiittisen kutsun yhteydessä.
- Vakioaikainen tarkistus: tuntematon versiotunnus hylätään välittömästi, ja summat vertaillaan tavu tavulta XOR-operaatiolla kumulatiivisesti.

## Tulosteen rakenne

- Siirtymä 0: versiotavu, joka määrittää käännösajassa asetetun lohkomäärän ja iteraatioiden säätimen.
- Siirtymät 1–17: satunnaissuola, joka generoidaan käyttöjärjestelmän turvallisesta satunnaislähdeestä.
- Siirtymät 17–49: johdettu tarkistussumma, joka poimitaan [blake2](https://crates.io/crates/blake2) -kirjaston muuttuvan pituisen hashauksen avulla.

## Parametrisäätimet

- `VER_V1`: oletusarvoinen sekasäädin, 4 MiB muistia ja kolme iteraatiokierrosta.
- `VER_V2`: herkkä sekasäädin, 16 MiB muistia ja kolme iteraatiokierrosta.
- `VER_V1_IMHF`: täysin datasta riippumaton säädin, 4 MiB muistia ja kolme iteraatiokierrosta.

## Käyttöesimerkki

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Laske hashi oletusarvoisella säätimellä ja järjestelmän satunnaissuolalla
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Käytä täysin datasta riippumatonta säätintä kaikilla kierroksilla
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Käytä uudelleen automaattisesti nollautuvaa työtilapuskuria hashausta ja tarkistusta varten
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

## Käyttöliittymäseloste

- `hash`: luo kiinteänmittainen salasananhashi oletusarvoisella säätimellä ja satunnaissuolalla.
- `hash_with_ver`: luo hashi määritetyllä versiosäätimellä ja satunnaissuolalla.
- `hash_with_ver_salt`: luo hashi määritetyllä versiosäätimellä ja ulkoisella suolalla, jolloin tulos on deterministinen.
- `hash_with_scratch`: laske hashi käyttämällä kutsujan hallussa olevaa työtilapuskuria.
- `verify`: tarkista salasana ja koodattu hashi vakioajassa; tuntematon versio palauttaa false.
- `verify_with_scratch`: suorita vakioaikainen tarkistus käyttämällä työtilapuskuria; eri säätimet palauttavat false.
- `needs_rehash`: palauttaa true, jos koodattu versio ei vastaa tavoitesäätintä tai versio on tuntematon.
- `Scratch`: yleinen muistimatriisi, jota voidaan käyttää uudelleen ja nollata eksplisiittisesti sekä joka nollautuu automaattisesti destruktorissa.
