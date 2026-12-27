# drs_kdf

Memoria-malfacila ŝlosila-haŝa biblioteko bazita sur hibrida profunda-robusta kaj bitinversia grafa strukturo, uzanta du-dimensian BlaMka-ĉiklan funkcion kaj konstantlongan salitan binaran eliron, kaj provizanta plurplatforman sekuran vektoran akcelon per [fearless_simd](https://crates.io/crates/fearless_simd).

## Karakterizaĵoj

- Ununura determinisma memorgrafo: la unua ĉiklo uzas pure datumsendependajn profunda-robustajn kaj bitinversiajn grafeajn laterojn, evitante tempajn flankkanalojn pro komuna kaŝmemoro inter pluraj tenantoj.
- Rezisto kontraŭ kompromisoj per speciala aparataro: la defaŭlta hibrida nivelo enkondukas datumdependajn memoralirojn en postaj ĉikloj; disponeblas ankaŭ tute datumsendependa nivelo por ĉiuj ĉikloj.
- Konstantlonga binara kodo: la eliro havas fiksan longon de 49 bajtoj, sinsekve enhavante version, hazardan salon kaj kontrolan resumon.
- Reuzo kaj aŭtomata nuligo: ĝi provizas ĝeneralan laborspacaĵan buferon, kies bajtojn ĝi volatile nuligas ĉe eliro el la skopo aŭ je eksplicita voko.
- Konstanttempa kontrolado: nekonataj versioj estas rekte rifuzataj, kaj la resumoj estas komparataj per bajt-post-bajt XOR-kumulado.

## Elira aranĝo

- Ofseto 0: versia bajto, kiu mapas la kompilempokan nombron de blokoj al la ĉikla nivelo.
- Ofsetoj 1 ĝis 17: hazarda salo, generita per sekura hazarda fonto de la operaciumo.
- Ofsetoj 17 ĝis 49: derivita kontrola resumo, eltirita per la variabla-elira haŝado de [blake2](https://crates.io/crates/blake2).

## Parametraj niveloj

- `VER_V1`: defaŭlta hibrida nivelo, 4 MiB da memoro, tri ĉikloj.
- `VER_V2`: altsentema hibrida nivelo, 16 MiB da memoro, tri ĉikloj.
- `VER_V1_IMHF`: tute datumsendependa nivelo por ĉiuj ĉikloj, 4 MiB da memoro, tri ĉikloj.

## Ekzemploj de uzo

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Kalkuli haŝon per la defaŭlta nivelo kaj sistema hazarda salo
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Uzi tute datumsendependan nivelon por ĉiuj ĉikloj
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Reuzi aŭtomate nuligitan laborspacaĵan buferon por kalkuli haŝon kaj fari kontroladon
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

## Interfaca priskribo

- `hash`: generas konstantlongan ŝlosila-haŝon per la defaŭlta nivelo kaj hazarda salo.
- `hash_with_ver`: specifas version kaj generas hazardan salon.
- `hash_with_ver_salt`: specifas version kaj eksteran salon, produktante determinisman rezulton.
- `hash_with_scratch`: kalkulas haŝon per laborspacaĵa bufero posedata de la vokanto.
- `verify`: faras konstanttempan kontroladon de la ŝlosilo kontraŭ la kodita haŝo; nekonata versio revenas false.
- `verify_with_scratch`: faras konstanttempan kontroladon per reuzita laborspacaĵa bufero; malkongrua nivelo revenas false.
- `needs_rehash`: revenas true kiam la kodita versio ne kongruas kun la celnivelo aŭ estas nekonata.
- `Scratch`: ĝenerala memormatrico, kiu subtenas reuzon, eksplicitan nuligon kaj aŭtomatan nuligon ĉe detruo.
