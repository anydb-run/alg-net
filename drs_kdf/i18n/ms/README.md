# drs_kdf

Pustaka pencincangan kata laluan sukar memori berasaskan struktur graf keteguhan kedalaman hibrid dan pembalikan bit, menggunakan fungsi pusingan BlaMka dua dimensi serta output binari berpanjang tetap bergaram, dan menyediakan pecutan vektor selamat rentas platform melalui [fearless_simd](https://crates.io/crates/fearless_simd).

## Ciri-ciri

- Graf memori deterministik bebenang tunggal: pusingan pertama menggunakan sisi graf keteguhan kedalaman dan pembalikan bit yang bebas data sepenuhnya, bagi mengelakkan saluran sisi pemasaan cache kongsi antara berbilang penyewa.
- Pertimbangan daya tahan terhadap perkakasan khusus: mod hibrid lalai memperkenalkan akses memori bergantung data dalam pusingan berikutnya, dengan mod bebas data sepenuhnya untuk semua pusingan sebagai pilihan.
- Pengekodan binari berpanjang tetap: output ditetapkan pada 49 bait, masing-masing ialah nombor versi, garam rawak dan ringkasan semakan.
- Penggunaan semula dan pembersihan automatik: menyediakan penimbal ruang kerja generik yang dipadamkan bait demi bait apabila keluar dari skop atau dipanggil secara eksplisit.
- Semakan masa malar: nombor versi yang tidak diketahui ditolak serta-merta, manakala perbandingan ringkasan menggunakan pengumpulan XOR bait demi bait.

## Susun atur output

- Ofset 0: bait versi, memetakan bilangan blok masa kompilasi dan mod pusingan.
- Ofset 1 hingga 17: garam rawak, dijana daripada sumber rawak selamat sistem pengendalian.
- Ofset 17 hingga 49: ringkasan semakan terbitan, diekstrak melalui pencincangan output boleh ubah [blake2](https://crates.io/crates/blake2).

## Mod parameter

- `VER_V1`: mod hibrid lalai, memori 4 MiB, tiga pusingan lelaran.
- `VER_V2`: mod hibrid sensitif tinggi, memori 16 MiB, tiga pusingan lelaran.
- `VER_V1_IMHF`: mod bebas data sepenuhnya untuk semua pusingan, memori 4 MiB, tiga pusingan lelaran.

## Demonstrasi penggunaan

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Kira cincangan menggunakan mod lalai dan garam rawak sistem
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Gunakan mod bebas data sepenuhnya untuk semua pusingan
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Gunakan semula penimbal ruang kerja yang dipadamkan secara automatik untuk melaksanakan cincangan dan semakan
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

## Penerangan antara muka

- `hash`: jana cincangan kata laluan berpanjang tetap menggunakan mod lalai dan garam rawak.
- `hash_with_ver`: tentukan mod versi dan jana garam rawak.
- `hash_with_ver_salt`: tentukan mod versi dan nilai garam luaran untuk menghasilkan output deterministik.
- `hash_with_scratch`: gunakan semula penimbal ruang kerja yang dipegang oleh pemanggil untuk mengira cincangan.
- `verify`: semak kata laluan dan cincangan yang diekodkan dalam masa malar; versi tidak diketahui mengembalikan palsu.
- `verify_with_scratch`: gunakan semula penimbal ruang kerja untuk melaksanakan semakan masa malar; mod yang tidak sepadan mengembalikan palsu.
- `needs_rehash`: mengembalikan benar apabila versi yang diekodkan tidak sepadan dengan mod sasaran atau merupakan versi tidak diketahui.
- `Scratch`: matriks memori generik yang menyokong penggunaan semula, pembersihan eksplisit dan pembersihan automatik semasa pemusnahan.
