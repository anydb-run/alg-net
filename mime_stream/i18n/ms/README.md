# mime_stream

Parser dan pembina mesej RFC 5322 serta MIME aliran tunggal, bersama mesin keadaan telus titik untuk SMTP.

Untuk pautan penerimaan, pengindeksan dan penghantaran e-mel; menyahkod perkataan bertanda, menganalisis aliran pada sebarang sempadan bait, mengesan kedudukan asal lampiran, melindungi daripada suntikan pengepala, serta penyahgandaan dan penyingkiran penduaan titik — kesemuanya tanpa regex.

## Ciri-ciri

- Mesin keadaan terhingga aliran tunggal, menyokong suapan dalam blok bait sebarangan, dengan keluaran yang konsisten dengan analisis paket penuh
- Mengekstrak medan sampul, bilangan gelung dan ringkasan teks biasa; ringkasan dipotong dengan selamat mengikut sempadan aksara UTF-8
- Merekod dengan tepat julat mula dan tamat bagi lampiran `multipart` berbilang peringkat dalam aliran bait asal, tanpa menyimpan cache kandungan lampiran
- Menyekat dengan ketat pengepala tunggal yang terlalu panjang, had bait keseluruhan pengepala yang dilebihi, dan kedalaman penindanan yang melampaui
- Menyahkod perkataan bertanda RFC 2047 tanpa regex, menyokong Base64, Quoted-Printable dan pengguguran ruang antara perkataan bersebelahan
- Pembina mesej RFC 5322 yang mematuhi standard, menyekat suntikan CRLF dalam nama dan nilai pengepala
- Mesin keadaan untuk penyahgandaan dan penyingkiran penduaan titik SMTP RFC 5321 tanpa peruntukan memori, dengan pulangan tepat bagi bilangan bait yang telah digunakan

## Demonstrasi penggunaan

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Bina mesej RFC 5322 yang mematuhi standard
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Suapkan kepada parser secara aliran dalam blok kecil
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Nyahkod perkataan bertanda RFC 2047 secara berasingan
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Lakukan penyahgandaan dan penyingkiran penduaan titik SMTP secara ulang-alik
  let mut stuffed = Vec::new();
  let mut stuffer = DotStuffer::new();
  stuffer.push(&raw, &mut stuffed);
  stuffer.finish(&mut stuffed);

  let mut restored = Vec::new();
  let mut unstuffer = DotUnstuffer::new();
  let step = unstuffer.push(&stuffed, &mut restored)?;
  assert_eq!(
    step,
    DotStep::Done {
      consumed: stuffed.len()
    }
  );
  assert_eq!(restored, raw);
  println!("dot_roundtrip_len={}", restored.len());
  Ok(())
}
```

## Penerangan antara muka

- `ParserCfg`: Konfigurasi had untuk analisis aliran, termasuk `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` dan `max_snippet_byte`
- `MimeParser`: Mesin keadaan untuk analisis aliran, menyediakan `new`, `feed` dan `finish`
- `ParsedMail`: Hasil analisis, termasuk `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` dan `attachment_li`
- `AttachmentMeta`: Metadata lampiran, termasuk `part_idx`, `file_name`, `content_type`, `disposition`, `offset` dan `len`
- `decode_rfc2047`: Menyahkod perkataan bertanda RFC 2047 tanpa regex, menyokong penukaran selamat antara UTF-8, ASCII dan ISO-8859-1
- `MailBuilder`: Pembina mesej RFC 5322, menyokong `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` dan `finish`
- `DotStuffer`: Mesin keadaan untuk penyahgandaan titik SMTP, menyediakan `new`, `push` dan `finish`
- `DotUnstuffer`: Mesin keadaan untuk penyingkiran penduaan titik SMTP, menyediakan `new` dan `push`, serta mengembalikan `DotStep` untuk menunjukkan sama ada proses telah tamat dan bilangan bait yang telah digunakan
- `Error`: Enumerasi ralat, merangkumi `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` dan `InvalidDotStream`
