# drs_kdf

Pirtûkxaneya heşkirina şîfren bi dijwariya bîrê ya li ser bingeha grafên tevlihevkirî yên bihêziya kûrahî û vegerandina bitan; fonksiyona gera BlaMka ya du-rehendî, derana binary ya bi dirêjahiya sabît û xwêkirî, û lezandina ewle ya vektoran li ser platformên cuda bi [fearless_simd](https://crates.io/crates/fearless_simd) bikar tîne.

## Taybetmendî

- Grafê bîrê yê diyarker yê yek-têrî: di gera yekem de qiraxên grafê yên bihêziya kûrahî û vegerandina bitan ên bi temamî ne-girêdayî daneyan bi kar tîne da ku rêçên aliyê demî yên di nav kachê parvekirî ya pir-destxwer de dûr bixe.
- Berxwedana li hember hevsengiya alavên taybet: asta tevlihev a standard di gerên paşîn de gihîştina bîrê ya bi daneyan girêdayî têkeve; asta bijare ya hemû-geran a bi temamî ne-girêdayî daneyan jî heye.
- Kodkirina binary ya bi dirêjahiya sabît: derana sabît 49 bayt e, bi rêzê hejmara guhertoyê, xwêya tesadufî û kurtasiya piştrastkirinê.
- Ji nû ve bikaranîn û paqijkirina xweber: bûfera cihê kar a giştî peyda dike; dema ji qada bandorê derkeve an bi awayekî eşkere were gazîkirin, her peyv bi awayekî windahî tê paqijkirin.
- Piştrastkirina bi dema sabît: hejmara guhertoyê ya nenas rasterast tê redkirin; berawirdkirina kurtasiyê bi komkirina XOR-a her baytî pêk tê.

## Rêzkirina deranê

- Ofseta 0: bayta guhertoyê, ku hejmara blokan a di dema derbirînê de û asta geranê nîşan dide.
- Ofseta 1 heta 17: xwêya tesadufî, ji çavkaniya ewle ya tesadufiyê ya pergala xebitandinê tê hilberandin.
- Ofseta 17 heta 49: kurtasiya piştrastkirinê ya derxistî, ji derana guhêrbar a heşa [blake2](https://crates.io/crates/blake2) tê wergirtin.

## Astên parametreyan

- `VER_V1`: asta tevlihev a standard, 4 MiB bîr, sê gerên dubarekirinê.
- `VER_V2`: asta tevlihev a bi hestiyariya bilind, 16 MiB bîr, sê gerên dubarekirinê.
- `VER_V1_IMHF`: asta hemû-geran a bi temamî ne-girêdayî daneyan, 4 MiB bîr, sê gerên dubarekirinê.

## Nîşandana bikaranînê

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Bi asta standard û xwêya tesadufî ya pergalê heş hesab bikin
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Bi asta hemû-geran a ne-girêdayî daneyan kar bikin
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Bûfera cihê kar a xweber-paqijker ji bo hesabkirina heş û piştrastkirinê bi kar bînin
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

## Ravekirina navgînan

- `hash`: bi asta standard û xwêya tesadufî heşa şîfreyê ya bi dirêjahiya sabît çê dike.
- `hash_with_ver`: asta guhertoyê diyar dike û xwêya tesadufî çê dike.
- `hash_with_ver_salt`: asta guhertoyê û nirxa xwê ya derveyî diyar dike û encameke diyarker derdixe.
- `hash_with_scratch`: bûfera cihê kar a di destê gazîker de ji nû ve bi kar tîne da ku heş hesab bike.
- `verify`: di dema sabît de şîfre û heşa kodkirî piştrast dike; ji bo guhertoya nenas derew vedigere.
- `verify_with_scratch`: bûfera cihê kar ji nû ve bi kar tîne da ku piştrastkirina bi dema sabît pêk bîne; heke ast li hev neyê, derew vedigere.
- `needs_rehash`: heke guhertoya kodkirî bi asta armanc re li hev neyê an guhertoyek nenas be, rast vedigere.
- `Scratch`: matrîseke bîrê ya giştî ye ku piştgirî dide ji nû ve bikaranînê, paqijkirina eşkere û paqijkirina xweber di dema hilweşandinê de.
