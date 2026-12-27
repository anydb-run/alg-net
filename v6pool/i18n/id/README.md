# Kumpulan Awalan IPv6 /64 dan Penyandian-Dekoding Nama Domain Balik Tanpa Status

`v6pool` menyediakan tipe nilai awalan IPv6 `/64`, penghindaran dan penurunan deterministik ID antarmuka cadangan, penyandian-dekoding dua arah `ip6.arpa.` tanpa alokasi, serta penyandian-dekoding nama host DNS balik dengan konfirmasi maju tanpa status.

Meskipun `std` dinonaktifkan secara default, pustaka ini tetap dapat digunakan dalam lingkungan `no_std` dengan `alloc`. Penyandian-dekoding inti tidak bergantung pada ekspresi reguler maupun kerangka serialisasi; hashing secara seragam menggunakan [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Penggunaan

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Membangun awalan /64 dari alamat dan mengosongkan bit host.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Alamat IPv6 yang sah"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Segmen jaringan yang sah")
  );

  // Menurunkan ID antarmuka non-cadangan secara deterministik.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Melakukan penyandian-dekoding dua arah ip6.arpa. di atas buffer tumpukan.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Bolak-balik dua arah untuk nama host maju dan balik tanpa status.
  let fqdn = encode_fcrdns(iid, "mx1", "example.com")?;
  assert_eq!(
    decode_fcrdns(&fqdn, "example.com"),
    Some(("mx1".into(), iid))
  );

  println!("addr={addr}");
  println!("arpa={arpa}");
  println!("fqdn={fqdn}");
  Ok(())
}
```

## Deskripsi Antarmuka

### Prefix64

Menyimpan byte awalan jaringan dalam urutan big-endian, mendukung pembuatan, pemeriksaan keanggotaan, dan penggabungan alamat.

- `from_octets`: Membangun awalan `/64` dari array byte big-endian.
- `from_ipv6`: Memotong 64 bit teratas alamat dan memmasking bit host.
- `octets`: Mengembalikan array byte awalan.
- `network`: Mengembalikan alamat dasar segmen dengan bit host dikosongkan.
- `contains`: Memeriksa apakah alamat termasuk dalam awalan `/64` saat ini.
- `compose`: Menggabungkan awalan dan ID antarmuka menjadi alamat IPv6 lengkap.

### Penghindaran dan Penurunan ID Cadangan

- `is_reserved_iid`: Menandai ancast router subnet `0`, gateway default `1`, semua bit rendah nol, segmen cadangan RFC 5453, segmen ancast subnet RFC 2526, serta segmen cadangan EUI-64 Ethernet IANA.
- `derive_iid`: Menurunkan ID antarmuka non-cadangan secara deterministik dengan menggabungkan nomor domain dan aljabar melalui `ihash::hash64`.
- `iid_from_seed`: Memetakan seed apa pun secara deterministik ke ID antarmuka non-cadangan.

### Nama Domain Balik ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Panjang byte tetap untuk nama domain balik `ip6.arpa.` standar dalam huruf kecil.
- `encode_ip6_arpa`: Menulis nibble terbalik dalam huruf kecil dan sufiks `.ip6.arpa.` ke dalam buffer tumpukan yang disediakan pemanggil, tanpa alokasi heap.
- `decode_ip6_arpa`: Mengurai domain `ip6.arpa` secara tidak peka huruf besar-kecil, memungkinkan ada atau tidaknya satu titik akhir, serta menolak karakter tidak sah, jumlah nibble nonstandar, dan sufiks yang salah.

### Penyandian-Dekoding Nama Host Tanpa Status

Menggunakan format `v6-<16位小写hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Memverifikasi kepatuhan karakter label dan domain akar terhadap spesifikasi domain, serta batasan non-kosong dan panjangnya; setelah dinormalisasi ke huruf kecil, hasilnya berupa nama host.
- `decode_fcrdns`: Mengurai nama host secara tidak peka huruf besar-kecil dan memungkinkan satu titik akhir; setelah memverifikasi domain akar dan label, mengembalikan label host dalam huruf kecil serta ID antarmuka.
