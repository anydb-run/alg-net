# drs_kdf

Knjižnica za hasiranje gesel, odporno na zahteve po pomnilniku, ki temelji na strukturi mešanega globinsko-robustnega grafa z obrnjenimi biti; uporablja dvodimenzionalno BlaMkino funkcijo kroga in binarni izhod stalne dolžine z soljo ter prek [fearless_simd](https://crates.io/crates/fearless_simd) zagotavlja varno vektorsko pospeševanje na več platformah.

## Značilnosti

- Deterministični pomnilniški graf v enovlaknem načinu: prva runda uporablja izključno od podatkov neodvisne robove globinsko-robustnega grafa z obrnjenimi biti, s čimer se izogne časovnemu stranskemu kanalu, ki ga povzročajo skupni predpomnilniki v okolju več najemnikov.
- Odpor proti namenski strojni opremi: privzeta mešana nastavitev v naslednjih rundah uvede od podatkov odvisen dostop do pomnilnika, na voljo pa je tudi možnost, da so vse runde popolnoma od podatkov neodvisne.
- Binarna koda stalne dolžine: izhod je dolg natanko 49 bajtov in zaporedoma vsebuje različico, naključno sol ter kontrolni povzetek.
- Ponovna uporaba in samodejno izničevanje: zagotavlja splošni predpomnilnik delovnega območja, ki se ob izstopu iz obsega ali ob eksplicitnem klicu besedo za besedo volatilno izniči.
- Časovno konstantno preverjanje: neznana različica se takoj zavrne, primerjava povzetkov pa poteka s seštevanjem po bajtovnem XOR-ju.

## Postavitev izhoda

- Premik 0: bajt različice, ki preslikava število blokov v času prevajanja in raven nastavitve.
- Premiki od 1 do 17: naključna sol, ustvarjena z varnim naključnim virom operacijskega sistema.
- Premik 17 do 49: izpeljani kontrolni povzetek, pridobljen z hash-funkcijo spremenljivega izhoda [blake2](https://crates.io/crates/blake2).

## Stopnje parametrov

- `VER_V1`: privzeta mešana stopnja, 4 MiB pomnilnika, tri krogi iteracije.
- `VER_V2`: visoko občutljiva mešana stopnja, 16 MiB pomnilnika, tri krogi iteracije.
- `VER_V1_IMHF`: stopnja, čisto neodvisna od podatkov v vseh krogih, 4 MiB pomnilnika, tri krogi iteracije.

## Primer uporabe

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Z uporabo privzete stopnje in sistemske naključne soli izračunaj hash.
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Uporaba stopnje, čisto neodvisne od podatkov v vseh krogih.
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Ponovna uporaba samodejno izničene delovne pufrice za izračun hash-a in preverjanje.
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

## Opis vmesnika

- `hash`: z uporabo privzete stopnje in naključne soli ustvari hash gesla stalne dolžine.
- `hash_with_ver`: določi različico stopnje in ustvari naključno sol.
- `hash_with_ver_salt`: določi različico stopnje in zunanjo vrednost soli, vrne determinističen rezultat.
- `hash_with_scratch`: ponovno uporabi delovni pufer, ki ga drži klicatelj, za izračun hash-a.
- `verify`: preverjanje gesla in kodiranega hash-a v konstantnem času; za neznano različico vrne laž.
- `verify_with_scratch`: ponovno uporabi delovni pufer za preverjanje v konstantnem času; če stopnja se ne ujema, vrne laž.
- `needs_rehash`: vrne res, če kodirana različica ni skladna s ciljno stopnjo ali je različica neznana.
- `Scratch`: generična pomnilniška matrika, ki podpira ponovno uporabo, eksplicitno izničevanje in samodejno izničevanje ob destruktiranju.
