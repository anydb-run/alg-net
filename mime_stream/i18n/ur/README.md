# mime_stream

RFC 5322 اور MIME کی واحد پاس اسٹریمنگ پیرسر، میسج بلڈر اور SMTP ڈاٹ ٹرانسپرینس اسٹیٹ مشین۔

میل وصول، انڈیکسنگ اور ڈیلیوری پائل لائن کے لیے، زیرو ریگیکس سے انکوڈڈ ورڈ ڈیکوڈنگ، کسی بھی بائٹ باؤنڈری پر اسٹریمنگ پارسنگ، ایٹاچمنٹ ریو آفسیٹ پوزیشننگ، ہیڈر انجیکشن تحفظ اور ڈاٹ ڈبلنگ ڈی ڈپلیکیشن۔

## خصوصیات

- واحد پاس اسٹریمنگ محدود اسٹیٹ مشین، کسی بھی بائٹ چانک فیڈنگ سپورٹ، آؤٹپٹ مکمل پیکیٹ پارسنگ سے مماثل
- انوائیپل فیلڈز، لوپ کاؤنٹس اور پلین ٹیکسٹ سنیپ شیٹس کی نکالنا، سنیپ شیٹس UTF-8 کاریکٹر باؤنڈری پر محفوظ تراش
- کثیر سطحی `multipart` ایٹاچمنٹس کے اصلی بائٹ اسٹریم میں ابتدائی اور اختتامی دائرو کا دقیق ریکارڈ، ایٹاچمنٹ باڈی کیش نہیں کی جاتی
- زیادہ لمبے سنگل ہیڈر، کل ہیڈر بائٹس کی حد سے تجاوز اور زیادہ گہری نسلیں کی سختی سے روک تھام
- زیرو ریگیکس RFC 2047 انکوڈڈ ورڈ ڈیکوڈنگ، Base64، Quoted-Printable اور مجاور ورڈ خلا ملاپ کی سپورٹ
- معیاری RFC 5322 میسج بلڈر، ہیڈر نام اور ویلیو میں CRLF انجیکشن کی روک تھام
- زیرو الائیکشن SMTP RFC 5321 ڈاٹ ڈبلنگ اور ڈی ڈپلیکیشن اسٹیٹ مشین، کھلائے گئے بائٹس کی عدد کی دقیق واپسی

## استعمال کی نمائش

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // معیاری RFC 5322 میسج تیار کریں
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // پیرسر کو چھوٹے چانکس میں اسٹریمنگ موڈ میں فیڈ کریں
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 انکوڈڈ ورڈز کو الگ سے ڈیکوڈ کریں
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP ڈاٹ ڈبلنگ اور ڈی ڈپلیکیشن راؤنڈ ٹریپ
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

## انٹرفیس تفصیل

- `ParserCfg` : اسٹریمنگ پارسنگ کی حدوں کی سیٹنگ، جس میں `max_header_line_byte`، `max_header_total_byte`، `max_nest_depth` اور `max_snippet_byte` شامل ہیں
- `MimeParser` : اسٹریمنگ پارس اسٹیٹ مشین، `new`، `feed`، `finish` فراہم کرتی ہے
- `ParsedMail` : پارسنگ کا نتیجہ، جس میں `from`، `to_li`، `cc_li`، `subject`، `date`، `message_id`، `in_reply_to`، `auto_submitted`، `received_cnt`، `snippet` اور `attachment_li` شامل ہیں
- `AttachmentMeta` : ایٹاچمنٹ میٹا ڈیٹا، جس میں `part_idx`، `file_name`، `content_type`، `disposition`، `offset` اور `len` شامل ہیں
- `decode_rfc2047` : زیرو ریگیکس RFC 2047 انکوڈڈ ورڈ ڈیکوڈنگ، UTF-8، ASCII اور ISO-8859-1 محفوظ تبدیلی کی سپورٹ
- `MailBuilder` : RFC 5322 میسج بلڈر، `from`، `to`، `cc`، `subject`، `date`، `message_id`، `reply_to`، `references`، `received`، `header`، `body_text` اور `finish` کی سپورٹ
- `DotStuffer` : SMTP ڈاٹ ڈبلنگ اسٹیٹ مشین، `new`، `push`، `finish` فراہم کرتی ہے
- `DotUnstuffer` : SMTP ڈاٹ ڈی ڈپلیکیشن اسٹیٹ مشین، `new`، `push` فراہم کرتی ہے، `DotStep` واپس کرتی ہے جو ختم ہونے کی حالت اور کھلائے گئے بائٹس کی عدد کی نشاندہی کرتا ہے
- `Error` : ایرر انم، جس میں `HeaderTooLarge`، `HeaderLineTooLong`، `MaxNestDepth`، `CrlfInjection`، `MalformedHeader`، `MalformedMime` اور `InvalidDotStream` شامل ہیں
