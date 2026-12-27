# drs_kdf

Llyfrgell haśio cyfrinair gwaen mewn gofal, seiliedig ar strwythur graff gwydn dyfnedd cymysg a gwrthdroi bitiau, yn defnyddio ffwythiant olwyn BlaMka deu-dimensiwn a allbwn binârol â halwyn a hyd penodol, ac yn darparu cyflymiad vector diogel ar draws platfformau drwy [fearless_simd](https://crates.io/crates/fearless_simd).

## Nodweddion

- Graff gofal deterministig un-gwel: mae'r olwyn gyntaf yn defnyddio ymylon graff gwydn dyfnedd a gwrthdroi bitiau sy'n gwbl annibynnol ar ddata, gan osgoi sianel ochr amser o gachêr a rennir rhwng nifer o deinants.
- Cydbwysedd yn erbyn gweithrediad hardware arbenigol: mae'r llefel gymysg wrth reol yn cyflwyno mynediad at gofal sy'n dibynnu ar ddata mewn olwynion dilynol, gyda llefel opsiynol sy'n gwbl annibynnol ar ddata drwy'r holl olwynion.
- Codiad binârol â hyd penodol: mae'r allbwn yn sefydlog ar 49 bait, yn y drefn hon: rhif fersiwn, halwyn ar hap a chrynodeb gwiriad.
- Ailgyrchu a chliriad awtomatig: darperir byffer gwaith generig, sy'n cael ei glirio mewn ffordd fugil wrth adael ystod neu pan gaiff ei alw'n bennodol.
- Gwiriad amser cyson: gwrthodir rhif fersiwn anhysbys yn uniongyrchol, ac mae cymharu crynodebau yn defnyddio casglu XOR bait wrth bait.

## Trefniant yr allbwn

- Symudiad 0: bait fersiwn, yn mapio nifer y blociau ar adeg cyflwyno a llwlod olwyn.
- Symudiadau 1 i 17: halwyn ar hap, a gynhyrchir gan ffynhonnell hap ddiogel y system weithredu.
- Symudiadau 17 i 49: crynodeb gwiriad a deilliwyd, wedi'i echdynnu o haś allbwyd newidiol [blake2](https://crates.io/crates/blake2).

## Llwlodau paramedr

- `VER_V1`: llefel gymysg wrth reol, 4 MiB o gof, tri chylchrediad.
- `VER_V2`: llefel gymysg o ansicrwydd uwch, 16 MiB o gof, tri chylchrediad.
- `VER_V1_IMHF`: llefel gwbl annibynnol ar ddata drwy'r holl olwynion, 4 MiB o gof, tri chylchrediad.

## Dangos defnydd

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Cyfrifo haś gan ddefnyddio'r llefel wrth reol a halwyn hap y system
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Defnyddio'r llefel gwbl annibynnol ar ddata drwy'r holl olwynion
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Ailgyrchu'r byffer gwaith a glirir yn awtomatig i weithredu haśio a gwiriad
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

## Esboniad o'r rhyngwyneb

- `hash`: cynhyrchu haś cyfrinair â hyd penodol gan ddefnyddio'r llefel wrth reol a halwyn ar hap.
- `hash_with_ver`: nodi'r llefel fersiwn a chynhyrchu halwyn ar hap.
- `hash_with_ver_salt`: nodi'r llefel fersiwn a gwerth halwyn allanol, allbwytho canlyniad deterministig.
- `hash_with_scratch`: ailgyrchu'r byffer gwaith a dal gan y galwr i gyfrifo haś.
- `verify`: gwiriad amser cyson o'r cyfrinair a'r haś wedi'i godyddio; dychwelyd gwallgof ar gyfer fersiwn anhysbys.
- `verify_with_scratch`: ailgyrchu'r byffer gwaith i weithredu gwiriad amser cyson;
- `needs_rehash`：Pan fydd fersiwn yr amgôd yn anghydnaws â'r radd targed neu'n fersiwn anhysbys, dychwyllir gwir.
- `Scratch`：Matrics cof generig sy'n cefnogi ailddefnyddio, clirio pendant a chlirio awtomatig wrth ddadfeilio.
