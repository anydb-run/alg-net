# mime_stream

ເກືອບ RFC 5322 ແລະ MIME ເປັນຖ່ວງຮອບດຽວ, ສິ່ງສ້າງບົດຄວາມ ແລະ ເກນສະພາບ SMTP ຈຸດ ຫຼາກພາ.

ສຳຫຼັບເສັ້ນທາງການຮັບ, ເລກກະຕານ ແລະ ການສົ່ງອີເມວ, ແຍກ coding word ບໍ່ໃຊ້ regex, ເກືອບຖ່ວງຂອບເຂດ byte ທຸກປະເພດ, ຕັ້ງທີ່ offset ເດີມຂອງຟາຍເຊື່ອມ, ຫ້າມ header injection ແລະ ຈຸດບໍ່ກຳເນີດເດີມ.

## ຄຸນສົມບັດ

- ເກນສະພາບມີຈຳກັດເປັນຖ່ວງຮອບດຽວ, ຮອງຮັບການຝາກ chunk byte ທຸກປະເພດ, ຜົນຕັ້ງສຳຄັນກັບການແຍກ package ທັງໂຕ
- ຍາກຕົວໜ່ວຍ envelope field, ຄຳນຳນັບ loop ແລະ ສະບັບແປ້ນ text ເປັນພຽງ, ສະບັບແປ້ນແປຕາມຂອບເຂດ character UTF-8 ບໍ່ມີປັນຫາ
- ໝາຍບັນທຶກ interval ຫາດັບເດີມຂອງຟາຍເຊື່ອມ `multipart` ຫຼາຍລະດັບໃນ byte stream ເດີມ, ບໍ່ cache ເນື້ອຫາຟາຍເຊື່ອມ
- ຫ້າມແໜ້ນ header ໜຶ່ງຍາວເກີນ, ກະໜານ byte header ມັ້ງສູງ ແລະ ເຂດ nesting ໃນເກີນ
- ແຍກ RFC 2047 coding word ບໍ່ໃຊ້ regex, ຮອງຮັບ Base64, Quoted-Printable ແລະ ບໍ່ສູບ whitespace ງ່ອງ coding word ເຖິງກັນ
- ສິ່ງສ້າງບົດຄວາມ RFC 5322 ພິມກຳກັບ, ຫ້າມ CRLF injection ໃນ header name ແລະ header value
- ເກນສະພາບ SMTP RFC 5321 ຈຸດ double ແລະ ບໍ່ກຳເນີດເດີມ ບໍ່ allocation, ຜົນ byte ທີ່ໄດ້ໃຊ້ແນ່ນອນ

## ການສະແດງການໃຊ້

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // ສ້າງບົດຄວາມ RFC 5322 ພິມກຳກັບ
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // ຝາກ chunk ເຂົ້າ ເກືອບ ເປັນຖ່ວງ
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // ແຍກ RFC 2047 coding word ເປັນແຍກ
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP ຈຸດ double ແລະ ບໍ່ກຳເນີດເດີມ ເຄື່ອນໄຫວກັບໄປກັບມາ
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

## ຄຳອະທິບາຍ interface

- `ParserCfg`: ການຕັ້ງຄ່າຂອບເຂດການແຍກຖ່ວງ, ລວມ `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` ແລະ `max_snippet_byte`
- `MimeParser`: ເກນສະພາບການແຍກຖ່ວງ, ເປີດ `new`, `feed`, `finish`
- `ParsedMail`: ຜົນການແຍກ, ລວມ `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` ແລະ `attachment_li`
- `AttachmentMeta`: ແຖບ metadata ຂອງຟາຍເຊື່ອມ, ລວມ `part_idx`, `file_name`, `content_type`, `disposition`, `offset` ແລະ `len`
- `decode_rfc2047`: ແຍກ RFC 2047 coding word ບໍ່ໃຊ້ regex, ຮອງຮັບ UTF-8, ASCII ແລະ ISO-8859-1 ການແປສະບັບທີ່ເປັນປອດໄພ
- `MailBuilder`: ສິ່ງສ້າງບົດຄວາມ RFC 5322, ຮອງຮັບ `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` ແລະ `finish`
- `DotStuffer`: ເກນສະພາບ SMTP ຈຸດ double, ເປີດ `new`, `push`, `finish`
- `DotUnstuffer`: ເກນສະພາບ SMTP ຈຸດບໍ່ກຳເນີດເດີມ, ເປີດ `new`, `push`, ຜົນ `DotStep` ສະແດງວ່າໄດ້ຊ້ອນຫຼືບໍ່ ແລະ ຈຳນວນ byte ທີ່ໄດ້ໃຊ້
- `Error`: ການແຍກ error, ລວມ `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` ແລະ `InvalidDotStream`
