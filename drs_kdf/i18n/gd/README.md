# drs_kdf

Leabharlann hashaing facal-faire duilich a thaobh cuimhne, stèidhichte air structar grafaichean daingeann doimhne measgaichte agus tionndaidh-bit, a' cleachdadh fàinnealan BlaMka dà-mheudach agus toradh dàta-binèir le salainn de dh'fhaid sheasmhach, le luathachadh vectar sàbhailte ioma-àrd-ùrlair tro [fearless_simd](https://crates.io/crates/fearless_simd).

## Feartan

- Graf cuimhne cinnteach aon-snàithleach: anns a' chiad chuairt, thathar a' cleachdadh oirean grafaichean daingeann doimhne agus tionndaidh-bit nach eil an urra ri dàta idir, gus seallaidhean-taoibh ùine a sheachnadh ann an cache a chaidh co-roinn eadar ioma-cheann-casaidean.
- Co-rèiteachadh an aghaidh bathar-cruaidh sònraichte: aig an roghainn mheasgaichte àbhaisteach, thèid inntrigidhean cuimhne a tha an urra ri dàta a chur a-steach anns na cuairtean às dèidh; faodar roghainn a thaghadh far nach eil gin de na cuairtean an urra ri dàta.
- Còdachadh dàta-binèir de dh'fhaid sheasmhach: toradh seasmhach 49 bait, ann an òrdugh: àireamh dreach, salainn air thuaiream agus geàrr-chunntas dearbhaidh.
- Ath-chleachdadh agus sguabadh fèin-obrachail: bheir e seachad bufer raoin-obrach coitcheann, agus sguabaidh e gach faclair gu neo-sheasmhach nuair a thèid an raon-obrach a thoirt air falbh no nuair a thèid gairm gu follaiseach.
- Dearbhadh ùine sheasmhach: dhiùltar àireamhan dreach neo-aithnichte sa bhad, agus thathar a' cleachdadh XOR agus cruinneachadh bait air bhait airson geàrr-chunntasan a choimeas.

## Cruth an toraidh

- Offet 0: bait dreach, a tha a' mapadh àireamh nam blocaichean aig ùine-clàraidh agus roghainn nan cuairtean.
- Offet 1 gu 17: salainn air thuaiream, air a ghineadh le stòr suaimhneas sàbhailte an t-siostaim-obrachaidh.
- Offet 17 gu 49: geàrr-chunntas dearbhaidh air a dhervadh, air a tharraing le hashaing le toradh atharraichte stèidhichte air [blake2](https://crates.io/crates/blake2).

## Roghainnean paramadairean

- `VER_V1`: an roghainn mheasgaichte àbhaisteach, 4 MiB de chuimhne, trì cuairtean ath-aithris.
- `VER_V2`: roghainn mheasgaichte àrd-iomagain, 16 MiB de chuimhne, trì cuairtean ath-aithris.
- `VER_V1_IMHF`: roghainn far nach eil gin de na cuairtean an urra ri dàta,

## Sealladh cleachdaidh

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Hash a rhiarachadh le ìre àbhaisteach is saillt air thuaiream an t-siostaim
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Ìre làn-chuairt gu tur neo-eisimeileach de dhàta a chleachdadh
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Buffar raon-obrach glan-fèin a chleachdadh a-rithist airson hash is dearbhadh a dhèanamh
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

## Mìneachadh air na h-eadar-aghaidhean

- `hash`：Hash facal-faire le fad seasmhach a ghineadh le ìre àbhaisteach is saillt air thuaiream.
- `hash_with_ver`：Ìre dreach a shònrachadh is saillt air thuaiream a ghineadh.
- `hash_with_ver_salt`：Ìre dreach is luach saillt bhon taobh a-muigh a shònrachadh, toradh cinnteach a thoirt a-mach.
- `hash_with_scratch`：Buffar raon-obrach aig an gairmiche a chleachdadh a-rithist gus hash a rhiarachadh.
- `verify`：Facal-faire is hash còdaichte a dhearbhadh ann an ùine chunbhalach; ma tha an dreach neo-aithnichte, brèagha a thilleadh.
- `verify_with_scratch`：Ath-chleachd buafar sgìoba-obrach gus dearbhadh ùine sheasmhach a chur an gnìomh; ma tha mì-mheasgadhadh ìre ann, tilleadh fals.
- `needs_rehash`：Ma tha tionndad co-dhàimhe mì-cho-ionann ris an ìre spèis no ma tha e na thionndad neo-aithnichte, tilleadh fìor.
- `Scratch`：Maitrix cuimhne choitcheann, a' toirt taic do ath-chleachd, niallasachadh soilleir agus niallasachadh fèin-ghluasach aig àm deasgair.
