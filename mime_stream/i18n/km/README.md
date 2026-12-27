# mime_stream

កម្មវិធីវិភាគ RFC 5322 និង MIME លំហូរមួយជំហាន អ្នកសាងសង់សារ និងម៉ាស៊ីនស្ថានភាពចំណុចថ្លា SMTP។

សម្រាប់ខ្សែសង្វាក់ទទួល ស៊ីនុក និងដឹកជញ្ជូនអ៊ីម៉ែល អនុវត្តន៍ដោយគ្មានវិធានការ សម្រាប់បំប្រែពាក្យកូដ វិភាគលំហូរព្រំដែនប៊ីត្រូយស្តាសេរី កំណត់ទីតាំងបម្រែបម្រួលដើមរបស់ភ្ជាប់ ការពារការបញ្ចូលក្បាល និងការដកចេញចំណុចទ្វេរ។

## លក្ខណៈ

- ម៉ាស៊ីនស្ថានភាពលំហូរមួយជំហានដែលមានដែនកំណត់ គាំទ្រការដាក់ប៊ីត្រូយស្តាជាដុំតូច លទ្ធផលដូចគ្នានឹងការវិភាគបិទស៊ុបទាំងមូល
- យកដែនស្លាកសេរី ចំនួនវដ្ត និងសេម្មតេកស្តែ ដែលសេម្មតេកស្តែត្រូវបានកាត់យ៉ាងមានសុវត្ថិភាពតាមព្រំដែនតួអក្សរ UTF-8
- កតតាមត្រឹមត្រូវចន្លោះចាប់ផ្តើម និងបញ្ចប់របស់ភ្ជាប់ `multipart` កម្រិតច្រើនក្នុងលំហូរប៊ីត្រូយស្តាដើម មិនរក្សាទុកខ្លឹមសារភ្ជាប់
- ទទួលទុកយ៉ាងតឹងរ៉ឹង ស្តីងលើកោស ដែនកំណត់ប៊ីត្រូយស្តាសរុបកោស និងជាន់ស៊ីជម្រៅ
- បំប្រែពាក្យកូដ RFC 2047 ដោយគ្មានវិធានការ គាំទ្រ Base64 Quoted-Printable និងការដកចេញសណ្ឋានទំពាំងពាក្យប្រកបជាប់គ្នា
- អ្នកសាងសង់សារ RFC 5322 តាមស្តង់ដារ ទទួលទុកការបញ្ចូល CRLF ក្នុងឈ្មោះកោស និងតម្លៃកោស
- ម៉ាស៊ីនស្ថានភាពចំណុចទ្វេរ និងដកចេញការបកស្រាយ SMTP RFC 5321 ដោយគ្មានការចែកចាយ ត្រឡប់ចំនួនប៊ីត្រូយដែលបានប្រើប្រាស់ត្រឹមត្រូវ

## ការបង្ហាញការប្រើប្រាស់

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // សាងសង់សារ RFC 5322 តាមស្តង់ដារ
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // ដាក់ប៊ីត្រូយស្តាជាដុំតូចលំហូរចូលកម្មវិធីវិភាគ
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // បំប្រែពាក្យកូដ RFC 2047 ដោយឯករាជ្យ
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP ចំណុចទ្វេរ និងដកចេញការបកស្រាយ ទៅមក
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

## ការពន្យល់អំពីប្រេក

- `ParserCfg`៖ការកំណត់ដែនកំណត់សម្រាប់ការវិភាគលំហូរ រួមមាន `max_header_line_byte` `max_header_total_byte` `max_nest_depth` និង `max_snippet_byte`
- `MimeParser`៖ម៉ាស៊ីនស្ថានភាពវិភាគលំហូរ ផ្តល់ `new` `feed` `finish`
- `ParsedMail`៖លទ្ធផលវិភាគ រួមមាន `from` `to_li` `cc_li` `subject` `date` `message_id` `in_reply_to` `auto_submitted` `received_cnt` `snippet` និង `attachment_li`
- `AttachmentMeta`៖មេតាទាតាភ្ជាប់ រួមមាន `part_idx` `file_name` `content_type` `disposition` `offset` និង `len`
- `decode_rfc2047`៖បំប្រែពាក្យកូដ RFC 2047 ដោយគ្មានវិធានការ គាំទ្រការប្តូរប្តូរដែលមានសុវត្ថិភាពសម្រាប់ UTF-8 ASCII និង ISO-8859-1
- `MailBuilder`៖អ្នកសាងសង់សារ RFC 5322 គាំទ្រ `from` `to` `cc` `subject` `date` `message_id` `reply_to` `references` `received` `header` `body_text` និង `finish`
- `DotStuffer`៖ម៉ាស៊ីនស្ថានភាពចំណុចទ្វេរ SMTP ផ្តល់ `new` `push` `finish`
- `DotUnstuffer`៖ម៉ាស៊ីនស្ថានភាពដកចេញចំណុចទ្វេរ SMTP ផ្តល់ `new` `push` ត្រឡប់ `DotStep` បង្ហាញថាតើបានបញ្ចប់ឬទើប និងចំនួនប៊ីត្រូយដែលបានប្រើប្រាស់
- `Error`៖មេណូកំហុស រួមមាន `HeaderTooLarge` `HeaderLineTooLong` `MaxNestDepth` `CrlfInjection` `MalformedHeader` `MalformedMime` និង `InvalidDotStream`
