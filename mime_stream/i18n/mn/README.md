# mime_stream

Нэг хэлбэлхэлтэй урсал RFC 5322 болон MIME шинжлэгч, мессеж бүтээгч ба SMTP цэгийн хандалаг төлөвийн машин.

Мэйл хүлээж авах, индекслэх ба хүргэлтийн гинжид чиглэсэн, тэг regex-ээр кодлогдсон үгний задлага, аливаа байтын заагаар урсал шинжлэх, хавсралтын анхны шилжилтийг тодорхойлох, толгойн оролтын хамгаалалт ба цэгийн нэмэгдлийг хасахыг биелүүлдэг.

## Онцлогууд

- Нэг хэлбэлхэлтэй урсал хязгаарлагдсан төлөвийн машин, аливаа байтын хэсгүүдээр хүлээж авдаг, гарсан өгөгдөл бүтэн хуудасны шинжилгэнтэй ижил
- Хулсны хэсгүүдийг, даагнайн тооллыг болон цэвэр текстийн дүгнэлтийг авч, дүгнэлтийг UTF-8 үсгийн заагаар аюулгүй огцруулна
- Олон түвшинтэй `multipart` хавсралтуудын анхны байтын урсал дахь эхлэл-өгсөөн завсрыг нарийвчлан бичиж, хавсралтын агуулгыг кэшлэхгүй
- Хэт урт нэг толгой, толгойны нийт байтын дээд хязгаар ба хэт гүн түвшинлэлийг хатуу заана
- Тэг regex RFC 2047 кодлогдсон үгний задлага, Base64, Quoted-Printable болон зэргэлдээ үгний цэвэр зай хугацааг дэмждэг
- Стандарт RFC 5322 мессеж бүтээгч, толгойны нэр ба утга доторх CRLF оролтыг заана
- Тэг албан SMTP RFC 5321 цэгийн нэмэгдэл ба хасах төлөвийн машин, хэрэглэсэн байтын тоог нарийвчлан буцааж өгдөг

## Ашиглалтын жишээ

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Стандарт RFC 5322 мессеж бүтээх
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Бага хэсгээр урсал шинжлэгчид өгөх
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 кодлогдсон үгийг тусдаа задлах
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP цэгийн нэмэгдэл ба хасах харьцаа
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

## Интерфэйсийн тайлбар

- `ParserCfg`: урсал шинжилгээний дээд хязгаарын тохиргоо, `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` ба `max_snippet_byte`-г агуулна
- `MimeParser`: урсал шинжилгээний төлөвийн машин, `new`, `feed`, `finish`-ийг хангана
- `ParsedMail`: шинжилгээний үр дүн, `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` ба `attachment_li`-г агуулна
- `AttachmentMeta`: хавсралтын мета-мэдээлэл, `part_idx`, `file_name`, `content_type`, `disposition`, `offset` ба `len`-г агуулна
- `decode_rfc2047`: тэг regex RFC 2047 кодлогдсон үгний задлага, UTF-8, ASCII ба ISO-8859-1 аюулгүй хөрвүүлэлтийг дэмждэг
- `MailBuilder`: RFC 5322 мессеж бүтээгч, `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` ба `finish`-ийг дэмждэг
- `DotStuffer`: SMTP цэгийн нэмэгдэл төлөвийн машин, `new`, `push`, `finish`-ийг хангана
- `DotUnstuffer`: SMTP цэгийн хасах төлөвийн машин, `new`, `push`-ийг хангана, `DotStep`-ийг буцааж өгсөөн эсэх болон хэрэглэсэн байтын тоог заана
- `Error`: алдааны тоолон, `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` ба `InvalidDotStream`-ийг агуулна
