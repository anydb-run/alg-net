# drs_kdf

Memorian neketsia omentzen duen pasahitz-hash liburutegia, sakontasun-neketsitate hibridoari eta bit-iraulketako grafo-egiturei oinarritua; bi dimentsioko BlaMka errepikaketa-funtzioa eta luzera finkoko gatz-binariko irteera erabiltzen ditu, [fearless_simd](https://crates.io/crates/fearless_simd) bidez plataforma anitzetako bektore-azelerazio segurua eskainiz.

## Ezaugarriak

- Hari bakarreko memoria-grafo determinista: lehen errepikaketan datuekiko guztiz independenteak diren sakontasun-neketsitateko eta bit-iraulketako grafo-ertzak erabiltzen ditu, hainbat arduradunek elkarbanatutako zehaztugailuen denbora-alboko kanalak saihesteko.
- Hardware espezializatuaren aurkako oreka: lehenetsitako modu hibridoak datuekiko mendekotasuna duen memoriarako sarbidea sartzen du ondorengo errepikaketetan; aukeran, errepiketa guztietarako datuekiko guztiz independentea den modua ere erabil daiteke.
- Luzera finkoko kode binarioa: irteera beti 49 bytekoa da, eta ordenan bertsio-zenbakia, gatz ausarta eta egiaztapen-laburpena ditu.
- Berrerabilera eta automatikoko garbitzea: lan-eremuaren txanpon generikoa eskaintzen du; eskualdeari atera edo deialdi bidez argi esatean, byte bakoitza berehala garbitzen da.
- Denbora konstanteko egiaztapena: bertsio-zenbaki ezezagunak zuzenean baztertzen dira, eta laburpenak byte bakoitzaren XOR metaketaren bidez alderatzen dira.

## Irteeraren antolamendua

- 0 desplazamendua: bertsio-bytea; konpilazio-denborako bloke kopurua eta errepikaketa-maila mapatzen ditu.
- 1etik 17ra bitarteko desplazamendua: gatz ausarta; sistema eragilearen ausazkotasun-iturri segurutik sortzen da.
- 17tik 49ra bitarteko desplazamendua: ondorioztatutako egiaztapen-laburpena; [blake2](https://crates.io/crates/blake2) liburutegiko irteera aldakorreko hashetik ateratzen da.

## Parametro-mailak

- `VER_V1`: lehenetsitako modu hibridoa; 4 MiB memoria eta hiru errepikaketa.
- `VER_V2`: sentikortasun handiko modu hibridoa; 16 MiB memoria eta hiru errepikaketa.
- `VER_V1_IMHF`: errepiketa guztietarako datuekiko guztiz independentea den modua; 4 MiB memoria eta hiru errepikaketa.

## Erabilera-adibideak

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Hashea lehenetsitako mailarekin eta sistemako gatz ausartarekin kalkulatzea
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Errepiketa guztietarako datuekiko guztiz independentea den modua erabiltzea
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Berrerabilgarri eta automatikoki garbitzen den lan-eremuaren txanpona erabiliz hasha eta egiaztapena egitea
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

## Interfazearen deskribapena

- `hash`: lehenetsitako maila eta gatz ausarta erabiliz pasahitzaren luzera finkoko hasha sortzen du.
- `hash_with_ver`: bertsio-maila zehazten du eta gatz ausarta sortzen du.
- `hash_with_ver_salt`: bertsio-maila eta kanpoko gatz-balioa zehazten ditu, emaitza determinista lortzeko.
- `hash_with_scratch`: deitzaileak duen lan-eremuaren txanpona berrerabiliz hasha kalkulatzen du.
- `verify`: pasahitza eta kodetutako hasha denbora konstantean egiaztatzen ditu; bertsio ezezaguna bada, faltsua itzultzen du.
- `verify_with_scratch`: lan-eremuaren txanpona berrerabiliz denbora konstanteko egiaztapena egiten du; mailak bat ez badatoz, faltsua itzultzen du.
- `needs_rehash`: kodetutako bertsioa eta helburuko maila desberdinak direnean, edo bertsioa ezezaguna denean, egia itzultzen du.
- `Scratch`: memoria-matrize generikoa; berrerabilera eta argi garbitzea onartzen ditu, eta destrukzioan automatikoki garbitzen da.
