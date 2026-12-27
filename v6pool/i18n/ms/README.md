# Kolong Prefiks IPv6 /64 dan Penyandian/Pentranskodsian Domain Nama Terbalik Tanpa Keadaan

`v6pool` menyediakan jenis nilai prefiks IPv6 `/64`, pengelakan dan penurunan deterministik penanda antara muka terpelihara, penyandian/pentranskodsian dua hala sifar alokasi `ip6.arpa.`, serta penyandian/pentranskodsian nama hos DNS terbalik pengesahan hadapan tanpa keadaan.

Apabila `std` dinonaktifkan secara lalai, ia masih boleh digunakan dalam persekitaran `no_std` dengan `alloc`. Penyandian/pentranskodsian teras tidak bergantung pada ungkapan teratur dan bingkai siri, perencatan secara seragam menggunakan [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Penggunaan

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Bina prefiks /64 daripada alamat dan sifarkan bit hos.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Alamat IPv6 sah"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Segmen rangkaian sah")
  );

  // Turunkan penanda antara muka bukan terpelihara secara deterministik.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Laksanakan penyandian/pentranskodsian dua hala ip6.arpa. pada penimbal tumpuan.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Perjalanan dua hala nama hos hadapan dan terbalik tanpa keadaan.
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

## Penerangan Antara Muka

### Prefix64

Menyimpan bait prefiks rangkaian big-endian, menyokong pembinaan, ujian pengurnaan dan penyambungan alamat.

- `from_octets`: Membina prefiks `/64` daripada susunan bait big-endian.
- `from_ipv6`: Memotong 64 bit atas alamat dan menyifarkan bit hos.
- `octets`: Mengembalikan susunan bait prefiks.
- `network`: Mengembalikan alamat asas segmen rangkaian dengan bit hos disifarkan.
- `contains`: Menentukan sama ada alamat tersebut tergolong dalam prefiks `/64` semasa.
- `compose`: Menggabungkan prefiks dengan penanda antara muka untuk membentuk alamat IPv6 penuh.

### Pengelakan dan Penurunan Penanda Terpelihara

- `is_reserved_iid`: Menandakan anycast pengeset rangkaian bawah `0`, gerbang lalai `1`, bit rendah kesemuanya sifar, segmen terpelihara RFC 5453, segmen anycast rangkaian bawah RFC 2526 serta segmen terpelihara EUI-64 Ethernet IANA.
- `derive_iid`: Menggabungkan nombor domain dan generasi, menurunkan penanda antara muka bukan terpelihara secara deterministik melalui `ihash::hash64`.
- `iid_from_seed`: Memetakan sebarang benih secara deterministik kepada penanda antara muka bukan terpelihara.

### Domain Nama Terbalik ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Panjang bait tetap bagi domain nama terbalik `ip6.arpa.` huruf kecil piawai.
- `encode_ip6_arpa`: Menulis separuh-bait terbalik huruf kecil serta sufiks `.ip6.arpa.` ke dalam penimbal tumpuan yang disediakan oleh pemanggil, tanpa alokasi tumpukan.
- `decode_ip6_arpa`: Menafsir domain nama `ip6.arpa` tanpa kepekaan huruf besar/kecil, membenarkan dengan atau tanpa titik akhir tunggal, menolak aksara tidak sah, bilangan separuh-bait tidak piawai dan sufiks salah.

### Penyandian/Pentranskodsian Nama Hos Tanpa Keadaan

Menyediakan format `v6-<16 digit hex huruf kecil>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Menyahsahkan aksara piawai domain nama, bukan kosong serta kekangan panjang bagi label dan domain nama akar, kemudian menormalkan kepada huruf kecil sebelum mengesahkan nama hos.
- `decode_fcrdns`: Menafsir nama hos tanpa kepekaan huruf besar/kecil dan membenarkan titik akhir tunggal, menyahsahkan domain nama akar dan label sebelum mengembalikan label hos huruf kecil dan penanda antara muka.
