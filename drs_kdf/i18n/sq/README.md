# drs_kdf

Librarë hash-e fjalëshkalimesh me vështirësi në memoriam, e bazuar në strukturë të përzierë me brinjë grufe thelësishmërie me rezistencë dhe brinjë grufe inversimi të bitave, me funksion rruazesh 2D BlaMka dhe dalje binare të gjatësisë së fiksuar me kripë, duke ofruar nxitje sigure vektoriale ndërplatformore përmes [fearless_simd](https://crates.io/crates/fearless_simd).

## Karakteristika

- Graf memoriami deterministik me një vetëm: rruaza e parë përdor brinjë grufe thelësishmërie me rezistencë dhe inversimi të bitave plotësisht të pavarura nga të dhënat, duke shmangur kanalin anësor temporal të cache-it të ndarur midis shumë qiraxhinjve.
- Ekuilibër kundër hardware-it të dedikuar: niveli i përzierë i parazetshëm sjell qasje memoriami me varësi nga të dhënat në rruazat e mëvonshme, me mundësi për nivel të plotë të pavarur nga të dhënat në të gjitha rruazat.
- Kodim binar me gjatësi të fiksuar: dalje e fiksuar prej 49 bajtesh, në rend: numri i versionit, kripë e rastësishme dhe përmbledhje kontrolluese.
- Ripërdorim dhe pastrim automatik: ofron buffer gjeneralik të zonës së punimit, i zero-fiksuar vullvetar bajte pas bajte në dalje nga fusha e veprimit ose me thirrje të eksplicite.
- Verifikim me kohë konstante: numri i panjohur i versionit refuzohet menjëherë, krahasimi i përmbledhjes përdor akumulim me OXOR bajte pas bajte.

## Dispozicioni i daljes

- Zhvendosje 0: bajta e versionit, mapon numrin e bllokeve në kohë kompilimi dhe nivelin e rruazave.
- Zhvendosje 1 deri në 17: kripë e rastësishme, e gjeneruar nga burimi i sigurt i rastësishmërisë së sistemit operues.
- Zhvendosje 17 deri në 49: përmbledhje nxjerrëse kontrolluese, e nxjerrë nga hash me dalje të ndryshueshme bazuar në [blake2](https://crates.io/crates/blake2).

## Nivelet e parametrave

- `VER_V1`: niveli i përzierë i parazetshëm, 4 MiB memoriam, tre iterime.
- `VER_V2`: niveli i përzierë me ndjeshmëri të lartë, 16 MiB memoriam, tre iterime.
- `VER_V1_IMHF`: niveli i plotë i pavarur nga të dhënat në të gjitha rruazat, 4 MiB memoriam, tre iterime.

## Shembull përdorimi

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Llogarit hash me nivelin parazetshëm dhe kripën e rastësishme të sistemit
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Përdor nivelin e plotë të pavarur nga të dhënat në të gjitha rruazat
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Ripërdor buffer-in e zonës së punimit me pastrim automatik për të ekzektuar hash-in dhe verifikimin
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

## Përshkrim ndërfaqes

- `hash`: gjeneron hash fjalëshkalimesh me gjatësi të fiksuar duke përdorur nivelin parazetshëm dhe kripë të rastësishme.
- `hash_with_ver`: përcakton nivelin e versionit dhe gjeneron kripë të rastësishme.
- `hash_with_ver_salt`: përcakton nivelin e versionit dhe kripën e jashtme, jep rezultat deterministik.
- `hash_with_scratch`: ripërdor buffer-in e zonës së punimit që mbahet nga thirrësi për të llogaritur hash-in.
- `verify`: verifikim me kohë konstante i fjalëshkalimit me hash-in e koduar, kthen fals për version panjohur.
- `verify_with_scratch`: ripërdor buffer-in e zonës së punimit për verifikim me kohë konstante, kthen fals nëse niveli nuk përputhet.
- `needs_rehash`: kthen të vërtetë kur versioni i koduar nuk përputhet me nivelin synues ose kur është version panjohur.
- `Scratch`: matricë memoriami gjeneralike, mbështet ripërdorim, pastrim të eksplicit dhe pastrim automatik gjatë shkatëllimit.
