# drs_kdf

Minnuskrefið sifrahash-safn byggist á blandaðri djúpþolimynd- og bitaumbreytingar-myndbyggingu, notar tvíþetta BlaMka umferðafall og fastlengdar saltaðri tvinntölubirtingu, og veitir örugga vektorhröðun yfir plattformur með [fearless_simd](https://crates.io/crates/fearless_simd).

## Eiginleikar

- Einingþráðað ákvarðað minnuskrefimynd: fyrsta umferðin notar hreinlega frá gögnum óháðar djúpþolimynd- og bitaumbreytingar-hliðir, til að forðast fjölnotenda deilda búffu tíma hliðarás.
- Mótlögn gegn sérsniðnum hönnunar: sjálfgefin blandaður starfshleðsa innleiðir gagnagengra minniskrefur á eftirfylgjandi umferðum, valfrjálst frá gögnum óháður um allar umferðir.
- Fastlengd tvinntölukóðun: fastlengd birting 49 bæta, í röð útgáfunúmer, tilfallið salt og prófunarsamantekt.
- Endurnýting og sjálfvirkjari núllstilling: veitir sameiginleg starfsbúffa, núllstillt stafur fyrir stafur við lok skynsviðs eða skýrri köllun.
- Fasttíma prófun: óþekkt útgáfunúmer afvisti beint, samantektarsamætning notar bæti fyrir bæti xor samningu.

## Birtingaregildur

- Frávik 0: útgáfa bæti, samsvarar leikritmagn og umferðarhleðsla.
- Frávik 1 til 17: tilfarið salt, myndað með öruggri tilviljunartenglu stýrikerfis.
- Frávik 17 til 49: leiðsla samantekt, tekinn úr [blake2](https://crates.io/crates/blake2) breytilegri útgáfu hreifingu.

## Stillingarhlutir

- `VER_V1`: sjálfgefin blandaður hleðsla, 4 MiB minni, þrjár endurtekningar.
- `VER_V2`: háþróaður blendaður hleðsla, 16 MiB minni, þrjár endurtekningar.
- `VER_V1_IMHF`: frá gögnum óháður um allar umferðir, 4 MiB minni, þrjár endurtekningar.

## Notadæmi

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Reikna hash með sjálfgefinri hleðslu og kerfis tilviljunarsalti
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Nota frá gögnum óháða hleðslu um allar umferðir
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Endurnýta sjálfvirkja núllstillta starfsbúffu til hreifingar- og prófunar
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

## Gagnvismálsýrðir

- `hash`: búa til fastlengdar sifrahash með sjálfgefinri hleðslu og tilviljunarsalti.
- `hash_with_ver`: tilgreiða útgáfuhleðslu og mynda tilviljunarsalt.
- `hash_with_ver_salt`: tilgreiða útgáfuhleðslu og ytri saltgildi, skila ákvarðaðri niðurstöðu.
- `hash_with_scratch`: endurnýta starfsbúffu köllandans til hash útreiknings.
- `verify`: fasttíma prófun sifra og kóðaðs hash, óþekkt útgáfa skilar fals.
- `verify_with_scratch`: endurnýta starfsbúffu til fasttíma prófunar, ósamræmi hleðslu skilar fals.
- `needs_rehash`: skilar sannu þegar kóðuð útgáfa og markhleðsla mismuna eða er óþekkt útgáfa.
- `Scratch`: sameiginleg minnaþátta, styður endurnýtingu, skýrri núllstillingu og sjálfvirkja núllstillingu við sundrun.
