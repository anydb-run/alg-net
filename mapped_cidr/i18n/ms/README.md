# Padanan subrangka bagi alamat dwi-tindan

`CidrNet` meletakkan alamat IPv4 yang dipetakan kepada IPv6 dan alamat IPv4 asli dalam famili alamat yang sama untuk perbandingan. Semasa pembinaan, bit hos dibersihkan; semasa pemeriksaan berulang, hanya perlu menormalkan alamat dan membandingkan topeng. Penghuraian dan pertanyaan tidak memperuntukkan memori.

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

Gunakan `parse` untuk membaca subrangka dengan panjang awalan, atau gunakan `new` dengan menghantar alamat dan panjang awalan. Panjang awalan bagi alamat yang dipetakan, selepas ditolak 96, mestilah berada dalam julat IPv4; jika tidak, pembinaan akan gagal. `network` dan `prefix` mengembalikan hasil yang dinormalkan.

`contains` terlebih dahulu menormalkan alamat yang hendak disemak, kemudian membandingkannya dengan subrangka dalam famili yang sama. Oleh itu, subrangka lalai bagi IPv6 asli juga tidak merangkumi alamat yang dipetakan. Medan protokol yang perlu mengekalkan famili alamat asal perlu menyimpan nilai asalnya secara berasingan.
