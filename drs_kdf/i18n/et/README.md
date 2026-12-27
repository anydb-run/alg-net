# drs_kdf

Mäluraskusega paroolide hästikukogu, mis põhineb segatud sügavusrobustse ja bitipöördpildi struktuuril, kasutab kahemõõtmelist BlaMka voorufunktsiooni ja fikseeritud pikkusega soolaga binaarset väljundit ning pakub [fearless_simd](https://crates.io/crates/fearless_simd) kaudu platvormidevahelist turvalist vektorkiirendust.

## Omadused

- Ühetöötluseline deterministlik mälupilt: esimeses voorus kasutatakse puhtalt andmetest sõltumatuid sügavusrobustse ja bitipöördpildi servi, et vältida mitme üürniku jagatud vahemälu ajastuslikke kõrvalkanaleid.
- Spetsiaalse riistvara vastane kompromiss: vaikimisi segarežiim lisab järgnevates voorudes andmetest sõltuvat mäliguuri, valikuline on kõigis voorudes puhtalt andmetest sõltumatu režiim.
- Fikseeritud pikkusega binaarne kodeering: väljund on kindlalt 49 baiti, mis sisaldavad järjest versiooninumbrit, juhuslikku soola ja kontrollsummat.
- Taaskasutus ja automaatne nullimine: pakutakse üldist tööruumipuhvrit, mis nullitakse bait-baiditi volatiilselt kasutusalast väljumisel või selgesõnalise kutse korral.
- Konstantse ajaga kontroll: tundmatu versiooninumber lükatakse kohe tagasi, kokkuvõtmist võrreldakse bait-baiditi XOR-akkumuleerimisega.

## Väljundi paigutus

- Nihke 0 juures: versioonibait, mis kaardistab kompilatsiooniaegse plokkide arvu ja voorude režiimi.
- Nihked 1 kuni 17: juhuslik sool, mis genereeritakse operatsioonisüsteemi turvalisest juhuslikkuseallikast.
- Nihked 17 kuni 49: tuletatud kontrollsumma, mis ekstraheeritakse [blake2](https://crates.io/crates/blake2) muutliku pikkusega hästikust.

## Parameetrite režiimid

- `VER_V1`: vaikimisi segarežiim, 4 MiB mälu, kolm iteratsiooni.
- `VER_V2`: suure tundlikkusega segarežiim, 16 MiB mälu, kolm iteratsiooni.
- `VER_V1_IMHF`: kõigis voorudes puhtalt andmetest sõltumatu režiim, 4 MiB mälu, kolm iteratsiooni.

## Kasutusnäide

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Arvuta hästik vaikerežiimi ja süsteemi juhusliku soolaga
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Kasuta kõigis voorudes puhtalt andmetest sõltumatut režiimi
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Kasuta taaskasutatavat ja automaatselt nullivat tööruumipuhvrit hästiku arvutamiseks ja kontrollimiseks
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

## Liidesed

- `hash`: genereerib vaikerežiimi ja juhusliku soolaga fikseeritud pikkusega paroolihästiku.
- `hash_with_ver`: määrab versioonirežiimi ja genereerib juhusliku soola.
- `hash_with_ver_salt`: määrab versioonirežiimi ja välise soolaväärtuse, andes deterministliku tulemuse.
- `hash_with_scratch`: arvutab hästiku, kasutades kutsevaldaja tööruumipuhvrit.
- `verify`: kontrollib parooli ja kodeeritud hästikut konstantse ajaga; tundmatu versiooni korral tagastab vale.
- `verify_with_scratch`: teostab konstantse ajaga kontrolli, kasutades tööruumipuhvrit; režiimi mittevastavuse korral tagastab vale.
- `needs_rehash`: tagastab tõese, kui kodeeritud versioon ei vasta sihtrežiimile või on tundmatu.
- `Scratch`: üldine mälumatriits, mis toetab taaskasutust, selgesõnalist nullimist ja automaatset nullimist destruktsiooni ajal.
