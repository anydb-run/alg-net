# Pencocokan segmen jaringan alamat dual-stack

`CidrNet` membandingkan alamat IPv4 yang dipetakan ke IPv6 dengan alamat IPv4 asli dalam famili alamat yang sama. Saat konstruksi, bit host dihapus; saat pemeriksaan ulang, cukup normalisasi alamat dan bandingkan mask-nya. Baik parsing maupun kueri tidak mengalokasikan memori.

## Penggunaan

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Gunakan `parse` untuk membaca segmen jaringan beserta panjang prefiksnya, atau gunakan `new` dengan meneruskan alamat dan panjang prefiks. Panjang prefiks alamat yang dipetakan setelah dikurangi 96 harus berada dalam rentang IPv4; jika tidak, konstruksi akan gagal. `network` dan `prefix` mengembalikan hasil yang telah dinormalisasi.

`contains` terlebih dahulu menormalisasi alamat yang akan diperiksa, lalu membandingkannya dengan segmen jaringan dalam famili yang sama. Oleh karena itu, segmen jaringan default untuk IPv6 asli juga tidak mencakup alamat yang dipetakan. Untuk protokol yang perlu mempertahankan famili alamat asli, nilai aslinya harus disimpan secara terpisah.
