# Penyahkodan dan Pengekodan Format Baris Mesej DNS

Pustaka pengekodan dan penyahkodan mesej DNS untuk persekitaran `no_std`, bergantung pada `alloc` tetapi tidak bergantung pada `serde` atau ungkapan nalar. Merangkumi pengepala mesej, segmen soalan, rekod sumber, pemampatan nama domain, pembahagian teks terlalu panjang dan bingkai awalan panjang TCP, serta mengehadkan dengan ketat bilangan lompatan dan arah penunjuk pemampatan semasa peringkat penyahkodan.

## Ciri-ciri

- Sokongan penuh untuk `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` dan jenis tidak diketahui `Raw`
- Pengekodan nama domain mempunyai jadual pemampatan berkapasiti tumpukan tetap terbina dalam, tanpa memerlukan jadual cincangan pada heap, dan melumpuhkan pemampatan untuk nama domain sasaran `SRV` mengikut RFC 2782
- Penyahkodan nama domain mewajibkan penunjuk pemampatan merujuk ke hadapan secara ketat, menolak lompatan ke hadapan, rujukan kendiri, gelung, bilangan lompatan melebihi had, label terlalu panjang dan nama penuh terlalu panjang
- `TXT` terlalu panjang dikodkan secara automatik mengikut had maksimum segmen aksara, dan digabungkan semula tanpa kehilangan data semasa penyahkodan, menyokong secara langsung rekod seperti kunci awam RSA-2048
- `encode_with_limit` secara automatik mengundurkan rekod yang tidak lengkap apabila had dicapai, menetapkan tanda `TC` dan mengemas kini kiraan bagi setiap segmen
- Mengambil `reverse_owner_key` untuk kunci huruf kecil terbalik dan `normalize_name` untuk fungsi penormalan, memudahkan penyimpanan kunci-nilai tersusun dan pengunduran awalan tanda palang
- Mengambil `hinfo_rfc8482` untuk bantuan pembinaan serta pengekodan dan penyahkodan bingkai awalan panjang TCP

## Penggunaan

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Penormalan nama domain dan penjanaan kunci terbalik
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Membina pengepala mesej respons
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Pengekodan segmen automatik untuk TXT terlalu panjang, disertakan dengan HINFO RFC 8482 dan EDNS0 OPT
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

  // Pengekodan, penyahkodan dan pembungkusan bingkai TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Mengehadkan panjang mesej dan menetapkan TC secara automatik
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Penerangan antara muka

### Mesej dan bingkai

- `Message::encode`: Mengekod mesej DNS lengkap dan mengembalikan tatasusunan bait
- `Message::encode_with_limit`: Mengekod mengikut had maksimum bait; apabila had dicapai, ia mengundurkan rekod semasa, menetapkan `TC` dan memotong rekod berikutnya
- `Message::decode`: Menyahkan panjang, keselamatan penunjuk, sempadan setiap segmen rekod dan bait tambahan sebelum menyahkod menjadi `Message`
- `encode_tcp_frame`: Menambah awalan panjang dua bait dalam susunan bait besar, menolak mesej kosong dan mesej terlalu panjang
- `decode_tcp_frame_len`: Membaca awalan panjang dua bait dalam susunan bait besar, menolak awalan terpotong dan panjang sifar
- `hinfo_rfc8482`: Membina muatan rekod `HINFO` dengan `CPU` sebagai `RFC8482` dan `OS` kosong

### Nama domain dan teks

- `normalize_name`: Menyahkan panjang label dan nama penuh, membuang satu titik akhir dan menukar kepada huruf kecil ASCII; nama domain akar mengembalikan rentetan kosong
- `reverse_owner_key`: Menghasilkan bait huruf kecil ASCII secara terbalik mengikut label, dipisahkan dan diakhiri dengan `\0`; nama domain akar mengembalikan tatasusunan bait kosong
- `encode_txt`: Membahagikan hirisan bait dengan sebarang panjang kepada beberapa segmen aksara berawalan panjang dan menulisnya ke dalam penimbal; input kosong menulis satu bait sifar
- `decode_txt`: Membaca segmen aksara berturutan dan menggabungkannya semula tanpa kehilangan data menjadi tatasusunan bait

### Pemalar dan jenis

- Pemalar protokol: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` serta tanda pengepala `FLAG_*`
- Jenis enumerasi: `QType`, `RCode`, `RData`, `Error`
- Struktur: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
