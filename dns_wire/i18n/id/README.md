# Kodek Format Garis Pesan DNS

Pustaka kodek pesan DNS untuk lingkungan `no_std`, bergantung pada `alloc`, tidak bergantung pada `serde` maupun ekspresi reguler. Mencakup header pesan, bagian pertanyaan, catatan sumber daya, kompresi nama domain, segmentasi teks panjang, dan bingkai prefix panjang TCP, serta pembatasan ketat jumlah lompatan dan arah penunjuk kompresi pada tahap dekoding.

## Fitur

- Mendukung secara lengkap `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT`, dan tipe tidak dikenal `Raw`
- Pengkodean nama domain menggunakan tabel kompresi kapasitas stack tetap bawaan, tanpa memerlukan tabel hash di heap, dan sesuai RFC 2782 kompresi dinonaktifkan untuk nama domain target `SRV`
- Dekoding nama domain memaksa penunjuk kompresi hanya merujuk ke posisi sebelumnya secara ketat, menolak lompatan maju, self-referensi, loop, lompatan melebihi batas, label berlebihan, dan nama lengkap berlebihan
- `TXT` yang sangat panjang secara otomatis dipecah berdasarkan batas segmen karakter untuk dikodekan, disambung ulang tanpa kehilangan saat dekoding, langsung mendukung catatan jenis kunci publik RSA-2048
- `encode_with_limit` secara otomatis membatalkan kembali catatan yang belum lengkap saat melewati batas, menyetel flag `TC`, dan memperbarui penghitung setiap segmen
- Menyediakan fungsi `reverse_owner_key` untuk kunci kecil terbalik dan `normalize_name` untuk normalisasi, memfasilitasi penyimpanan key-value berurutan dan fallback prefix wildcard
- Menyediakan konstruksi pembantu `hinfo_rfc8482` serta kodek bingkai prefix panjang TCP

## Penggunaan

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalisasi nama domain dan pembuatan kunci terbalik
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Konstruksi header pesan respons
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // TXT sangat panjang dipecah otomatis, dilengkapi HINFO RFC 8482 dan OPT EDNS0
  let dkim = format!("v=DKIM1; k=rsa; p={}", "A".repeat(382));
  let msg = Message {
    header,
    question_li: vec![Question {
      name: owner.clone(),
      qtype: QType::A.code(),
      qclass: CLASS_IN,
    }],
    answer_li: vec![
      ResourceRecord {
        name: owner.clone(),
        rclass: CLASS_IN,
        ttl: 300,
        rdata: RData::A([93, 184, 216, 34]),
      },
      ResourceRecord {
        name: "default._domainkey.example.com".to_owned(),
        rclass: CLASS_IN,
        ttl: 300,
        rdata: RData::Txt(dkim.into_bytes()),
      },
      ResourceRecord {
        name: owner,
        rclass: CLASS_IN,
        ttl: 3600,
        rdata: hinfo_rfc8482(),
      },
    ],
    authority_li: Vec::new(),
    additional_li: vec![ResourceRecord::opt(
      EDNS_UDP_MAX,
      0x0000_8000,
      vec![EdnsOpt {
        code: 10,
        data: vec![1, 2, 3, 4],
      }],
    )],
  };

  // Kodek dan pengemasan bingkai TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Membatasi panjang pesan dan secara otomatis menyetel TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Penjelasan Antarmuka

### Pesan dan Bingkai

- `Message::encode`: mengodekan pesan DNS lengkap dan mengembalikan array byte
- `Message::encode_with_limit`: mengodekan berdasarkan batas byte; saat melewati batas, membatalkan kembali catatan saat ini, menyetel `TC`, dan memotong catatan berikutnya
- `Message::decode`: memvalidasi panjang, keamanan penunjuk, batas catatan setiap segmen, dan byte sisa, lalu mendekode menjadi `Message`
- `encode_tcp_frame`: menambahkan prefix panjang dua byte big-endian, menolak pesan kosong dan pesan melebihi batas
- `decode_tcp_frame_len`: membaca prefix panjang dua byte big-endian, menolak prefix terpotong dan panjang nol
- `hinfo_rfc8482`: membangun muatan catatan `HINFO` dengan `CPU` bernilai `RFC8482` dan `OS` kosong

### Nama Domain dan Teks

- `normalize_name`: memvalidasi panjang label dan nama lengkap, menghilangkan titik akhir tunggal serta mengonversi menjadi ASCII kecil; nama domain akar mengembalikan string kosong
- `reverse_owner_key`: mengoutput byte ASCII kecil dalam urutan label terbalik, dipisahkan dan diakhiri dengan `\0`; nama domain akar mengembalikan array byte kosong
- `encode_txt`: memecah slice byte sepanjang apa pun menjadi beberapa segmen karakter ber-prefix panjang dan menuliskannya ke buffer; input kosong menuliskan satu byte nol
- `decode_txt`: membaca segmen karakter berurutan dan menyambungkannya tanpa kehilangan menjadi array byte

### Konstanta dan Tipe

- Konstanta protokol: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` dan flag header pesan `FLAG_*`
- Tipe enumerasi: `QType`, `RCode`, `RData`, `Error`
- Struktur: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
