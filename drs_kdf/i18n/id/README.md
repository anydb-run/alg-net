# drs_kdf

Pustaka hashing kata sandi yang resisten memori berbasis struktur graf robust kedalaman campuran dan inversi bit, menggunakan fungsi putaran BlaMka dua dimensi dengan output biner berpanjang tetap berisi garam, serta menyediakan akselerasi vektor lintas platform yang aman melalui [fearless_simd](https://crates.io/crates/fearless_simd).

## Fitur

- Graf memori deterministik single-thread: putaran pertama menggunakan sisi graf robust kedalaman dan inversi bit yang sepenuhnya independen terhadap data, guna menghindari side-channel timing pada cache bersama multi-tenant.
- Penyeimbangan terhadap perangkat keras khusus: mode campuran bawaan memperkenalkan akses memori yang bergantung pada data pada putaran berikutnya, tersedia juga mode sepenuhnya independen terhadap data untuk semua putaran.
- Pengodean biner berpanjang tetap: output tetap 49 byte, terdiri dari nomor versi, garam acak, dan ringkasan verifikasi secara berurutan.
- Penggunaan ulang dan penghapusan otomatis: menyediakan buffer ruang kerja generik yang dihapus secara volatile per kata saat keluar cakupan atau dipanggil secara eksplisit.
- Verifikasi waktu konstan: nomor versi yang tidak dikenal langsung ditolak, perbandingan ringkasan menggunakan akumulasi XOR per byte.

## Tata letak output

- Offset 0: byte versi, memetakan jumlah blok saat kompilasi dan mode putaran.
- Offset 1 hingga 17: garam acak, dihasilkan oleh sumber keacakan aman sistem operasi.
- Offset 17 hingga 49: ringkasan verifikasi turunan, diekstrak dari hash output variabel [blake2](https://crates.io/crates/blake2).

## Mode parameter

- `VER_V1`: mode campuran bawaan, memori 4 MiB, tiga putaran iterasi.
- `VER_V2`: mode campuran sensitif tinggi, memori 16 MiB, tiga putaran iterasi.
- `VER_V1_IMHF`: mode sepenuhnya independen terhadap data untuk semua putaran, memori 4 MiB, tiga putaran iterasi.

## Contoh penggunaan

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Menghitung hash menggunakan mode bawaan dan garam acak sistem
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Menggunakan mode sepenuhnya independen terhadap data untuk semua putaran
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Menggunakan ulang buffer ruang kerja yang terhapus otomatis untuk menghitung dan memverifikasi hash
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

## Deskripsi antarmuka

- `hash`: menghasilkan hash kata sandi berpanjang tetap menggunakan mode bawaan dan garam acak.
- `hash_with_ver`: menentukan mode versi dan menghasilkan garam acak.
- `hash_with_ver_salt`: menentukan mode versi dan nilai garam eksternal, menghasilkan output deterministik.
- `hash_with_scratch`: menghitung hash dengan menggunakan ulang buffer ruang kerja yang dimiliki pemanggil.
- `verify`: memverifikasi kata sandi terhadap hash yang dikodekan dalam waktu konstan; versi yang tidak dikenal mengembalikan false.
- `verify_with_scratch`: menggunakan ulang buffer ruang kerja untuk verifikasi waktu konstan; mode yang tidak cocok mengembalikan false.
- `needs_rehash`: mengembalikan true jika versi yang dikodekan tidak sesuai dengan mode target atau merupakan versi yang tidak dikenal.
- `Scratch`: matriks memori generik yang mendukung penggunaan ulang, penghapusan eksplisit, dan penghapusan otomatis saat destruksi.
