# mime_stream

Parser streaming satu lintasan untuk RFC 5322 dan MIME, pembangun pesan, serta mesin status transparansi titik SMTP.

Berorientasi pada tautan penerimaan, pengindeksan, dan pengiriman email; mendukung dekoding kata berkode tanpa regex, parsing streaming di batas byte apa pun, pelokalan offset asli lampiran, perlindungan dari injeksi header, serta penggandaan dan penghapusan duplikat titik.

## Fitur

- Mesin status terbatas satu lintasan streaming, mendukung masukan byte dalam potongan apa pun, dengan output yang konsisten dengan parsing paket utuh
- Mengekstrak bidang amplop, hitungan iterasi, dan ringkasan teks polos; ringkasan dipotong aman di batas karakter UTF-8
- Mencatat secara tepat rentang awal dan akhir lampiran `multipart` multi-level dalam aliran byte asli, tanpa menyimpan cache isi lampiran
- Memblokir secara ketat header tunggal yang melebihi batas, total byte header yang melewati batas, serta kedalaman bersarang yang terlalu dalam
- Dekoding kata berkode RFC 2047 tanpa regex, mendukung Base64, Quoted-Printable, serta penggabungan spasi antar kata berdekatan
- Pembangun pesan RFC 5322 sesuai standar, memblokir injeksi CRLF pada nama dan nilai header
- Mesin status penggandaan dan penghapusan duplikat titik SMTP RFC 5321 tanpa alokasi, mengembalikan jumlah byte yang dikonsumsi secara tepat

## Demo penggunaan

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Membangun pesan RFC 5322 sesuai standar
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Memberikan data secara streaming dalam potongan kecil ke parser
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Mendekode kata berkode RFC 2047 secara mandiri
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Bolak-balik penggandaan dan penghapusan duplikat titik SMTP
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

## Deskripsi antarmuka

- `ParserCfg`: Konfigurasi batas parsing streaming, mencakup `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth`, dan `max_snippet_byte`
- `MimeParser`: Mesin status parsing streaming, menyediakan `new`, `feed`, `finish`
- `ParsedMail`: Hasil parsing, mencakup `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet`, dan `attachment_li`
- `AttachmentMeta`: Metadata lampiran, mencakup `part_idx`, `file_name`, `content_type`, `disposition`, `offset`, dan `len`
- `decode_rfc2047`: Dekoding kata berkode RFC 2047 tanpa regex, mendukung konversi aman ke UTF-8, ASCII, dan ISO-8859-1
- `MailBuilder`: Pembangun pesan RFC 5322, mendukung `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text`, dan `finish`
- `DotStuffer`: Mesin status penggandaan titik SMTP, menyediakan `new`, `push`, `finish`
- `DotUnstuffer`: Mesin status penghapusan duplikat titik SMTP, menyediakan `new`, `push`, mengembalikan `DotStep` yang menunjukkan apakah proses selesai dan jumlah byte yang dikonsumsi
- `Error`: Enumerasi kesalahan, mencakup `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime`, dan `InvalidDotStream`
