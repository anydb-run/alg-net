# drs_kdf

Knjižnica za hasiranje lozinki s memorijskom zahtjevnošću, zasnovana na hibridnoj dubinskoj robusnosti i strukturi grafa s inverzijom bitova, koristi dvodimenzionalnu BlaMka funkciju za rotaciju te binarni izlaz stalne duljine sa soli, a putem [fearless_simd](https://crates.io/crates/fearless_simd) pruža sigurno vektorsko ubrzanje na različitim platformama.

## Značajke

- Deterministički memorijski graf u jednom vlaknu: prva runda koristi isključivo granice grafa koje ne ovise o podacima, zasnovane na dubinskoj robusnosti i inverziji bitova, čime se izbjegavaju vremenski bočni kanali povezani sa zajedničkim predmemorijama među više najamnika.
- Kompromis radi otpornosti na specijalizirani hardver: zadana hibridna razina u kasnijim rundama uvodi pristup memoriji ovisan o podacima, uz mogućnost odabira razine u kojoj nijedna runda ne ovisi o podacima.
- Binarno kodiranje stalne duljine: izlaz je fiksno dug 49 bajtova i redom sadrži broj verzije, nasumičnu sol i kontrolni sažetak.
- Ponovna uporaba i automatsko brisanje: pruža generički predmemorijski prostor za rad koji se, pri izlasku iz opsega ili eksplicitnom pozivu, briše riječ po riječ.
- Provjera u konstantnom vremenu: nepoznati brojevi verzija izravno se odbijaju, a sažeci se uspoređuju zbrajanjem XOR-a bajt po bajt.

## Raspored izlaza

- Pomak 0: bajt verzije, koji preslikava broj blokova u vrijeme kompilacije i razinu runda.
- Pomaci od 1 do 17: nasumična sol, generirana sigurnim izvorom nasumičnosti operacijskog sustava.
- Pomaci od 17 do 49: izvedeni kontrolni sažetak, izdvojen pomoću hasa s promjenjivim izlazom iz [blake2](https://crates.io/crates/blake2).

## Razine parametara

- `VER_V1`: zadana hibridna razina, 4 MiB memorije, tri iteracije.
- `VER_V2`: hibridna razina visoke osjetljivosti, 16 MiB memorije, tri iteracije.
- `VER_V1_IMHF`: razina u kojoj sve runde ne ovise o podacima, 4 MiB memorije, tri iteracije.

## Primjer uporabe

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Izračunavanje hasa uz zadanu razinu i sustavnu nasumičnu sol
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Uporaba razine u kojoj sve runde ne ovise o podacima
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Ponovna uporaba predmemorijskog prostora za rad koji se automatski briše radi izračuna hasa i provjere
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

## Opis sučelja

- `hash`: generira has lozinke stalne duljine uz zadanu razinu i nasumičnu sol.
- `hash_with_ver`: generira has uz navedenu razinu verzije i nasumičnu sol.
- `hash_with_ver_salt`: generira deterministički izlaz uz navedenu razinu verzije i vanjsku sol.
- `hash_with_scratch`: izračunava has uz ponovnu uporabu predmemorijskog prostora za rad koji drži pozivatelj.
- `verify`: provjerava lozinku i kodirani has u konstantnom vremenu; za nepoznatu verziju vraća lažnu vrijednost.
- `verify_with_scratch`: provodi provjeru u konstantnom vremenu uz ponovnu uporabu predmemorijskog prostora za rad; ako se razine ne podudaraju, vraća lažnu vrijednost.
- `needs_rehash`: vraća istinitu vrijednost ako je kodirana verzija različita od ciljne razine ili je nepoznata.
- `Scratch`: generička memorijska matrica koja podržava ponovnu uporabu, eksplicitno brisanje i automatsko brisanje pri destrukciji.
