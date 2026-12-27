# drs_kdf

Isang memory-hard na password hashing library batay sa hybrid na depth-robust at bit-reversal graph structure, gumagamit ng two-dimensional na BlaMka round function at fixed-length na salted binary output, at nagbibigay ng cross-platform na secure vector acceleration sa pamamagitan ng [fearless_simd](https://crates.io/crates/fearless_simd).

## Mga Tampok

- Single-threaded deterministic memory graph: ang unang round ay gumagamit ng purong data-agnostic na depth-robust at bit-reversal graph edges, upang maiwasan ang multi-tenant shared-cache timing side channel.
- Trade-off laban sa dedicated hardware: ang default hybrid mode ay nagpapakilala ng data-dependent memory access sa mga susunod na round, at may opsyon para sa all-round pure data-agnostic mode.
- Fixed-length binary encoding: 49 bytes ang fixed output, na binubuo ng version number, random salt, at validation digest sa pagkakasunod-sunod.
- Pag-reuse at automatic zeroing: nagbibigay ng generic na workspace buffer, na bawat word ay volatile na sine-zero kapag umalis sa scope o kapag tahasang tinawag.
- Constant-time validation: direktang tinatanggihan ang hindi kilalang version number; ang paghahambing ng digest ay gumagamit ng byte-by-byte XOR accumulation.

## Layout ng Output

- Offset 0: version byte, na nagmamapa sa compile-time na block count at round mode.
- Offset 1 hanggang 17: random salt, na binuo ng secure random source ng operating system.
- Offset 17 hanggang 49: derived validation digest, na kinuha gamit ang variable-output hash ng [blake2](https://crates.io/crates/blake2).

## Mga Mode ng Parameter

- `VER_V1`: default hybrid mode, 4 MiB na memorya, tatlong round ng iteration.
- `VER_V2`: high-sensitivity hybrid mode, 16 MiB na memorya, tatlong round ng iteration.
- `VER_V1_IMHF`: all-round pure data-agnostic mode, 4 MiB na memorya, tatlong round ng iteration.

## Demo ng Paggamit

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Kalkulahin ang hash gamit ang default mode at system random salt
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Gamitin ang all-round pure data-agnostic mode
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Gamitin muli ang auto-zeroing na workspace buffer para sa hash at validation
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

## Mga Detalye ng Interface

- `hash`: bumuo ng fixed-length na password hash gamit ang default mode at random salt.
- `hash_with_ver`: tukuyin ang version mode at bumuo ng random salt.
- `hash_with_ver_salt`: tukuyin ang version mode at external salt value, at mag-output ng deterministic na resulta.
- `hash_with_scratch`: gamitin muli ang workspace buffer na hawak ng caller para kalkulahin ang hash.
- `verify`: constant-time na pag-validate ng password at encoded hash; magbalik ng false para sa hindi kilalang version.
- `verify_with_scratch`: gamitin muli ang workspace buffer para sa constant-time na validation; magbalik ng false kapag hindi tugma ang mode.
- `needs_rehash`: magbalik ng true kapag hindi tugma ang encoded version sa target mode o kapag hindi kilalang version.
- `Scratch`: generic na memory matrix, sumusuporta sa reuse, explicit na pag-zero, at automatic na pag-zero sa panahon ng destruction.
