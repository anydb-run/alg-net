# mime_stream

تجزیه‌گر جریان‌محور تک‌مرحله‌ای RFC 5322 و MIME، سازندهٔ پیام و ماشین حالت شفاف نقطه‌گذاری SMTP.

متمرکز بر زنجیرهٔ دریافت، نمایه‌سازی و تحویل ایمیل؛ بدون استفاده از عبارت منظم، رمزگشایی کلمات کدگذاری‌شده، تجزیهٔ جریان‌محور در هر مرز بایتی، یافتن جابه‌جایی اولیهٔ پیوست‌ها، محافظت در برابر تزریق سرصفحه و حذف تکرار نقطه‌گذاری.

## ویژگی‌ها

- ماشین حالت محدود جریان‌محور تک‌مرحله‌ای، با امکان ورود داده در بلوک‌های بایتی دلخواه؛ خروجیِ آن با تجزیهٔ بستهٔ کامل یکسان است
- استخراج فیلدهای پاکت، شمارش حلقه و خلاصهٔ متن ساده؛ خلاصه بر اساس مرزهای کاراکتری UTF-8 به‌شکل ایمن کوتاه می‌شود
- ثبت دقیق محدودهٔ شروع و پایان پیوست‌های چندلایهٔ `multipart` در جریان بایتی اولیه، بدون ذخیرهٔ موقت محتوای اصلی پیوست‌ها
- مسدودسازی سخت‌گیرانهٔ سرصفحه‌های تک‌خطی بیش‌ازحد طولانی، سقف کل بایت‌های سرصفحه و تو در تو شدن بیش‌ازحد
- رمزگشایی کلمات کدگذاری‌شدهٔ RFC 2047 بدون عبارت منظم، با پشتیبانی از Base64، Quoted-Printable و ادغام فاصله‌های بین کلمات مجاور
- سازندهٔ پیام استاندارد RFC 5322، با مسدودسازی تزریق CRLF در نام و مقدار سرصفحه‌ها
- ماشین حالت بدون تخصیص حافظه برای دو برابر کردن نقطه و حذف تکرار در SMTP RFC 5321، با برگرداندن دقیق تعداد بایت‌های مصرف‌شده

## نمونه استفاده

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // ساخت یک پیام استاندارد RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // ورود داده به تجزیه‌گر به‌صورت جریان بلوک‌های کوچک
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // رمزگشایی مستقل کلمات کدگذاری‌شدهٔ RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // دو برابر کردن نقطه و حذف تکرار در SMTP و بازگرداندن نتیجه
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

## توضیحات رابط

- `ParserCfg`: پیکربندی محدودیت‌های تجزیهٔ جریان‌محور، شامل `max_header_line_byte`، `max_header_total_byte`، `max_nest_depth` و `max_snippet_byte`
- `MimeParser`: ماشین حالت تجزیهٔ جریان‌محور، که `new`، `feed` و `finish` را ارائه می‌دهد
- `ParsedMail`: نتیجهٔ تجزیه، شامل `from`، `to_li`، `cc_li`، `subject`، `date`، `message_id`، `in_reply_to`، `auto_submitted`، `received_cnt`، `snippet` و `attachment_li`
- `AttachmentMeta`: متادیتای پیوست، شامل `part_idx`، `file_name`، `content_type`، `disposition`، `offset` و `len`
- `decode_rfc2047`：کدگشایی کلمات کدشده RFC 2047 بدون منظم‌نگار، با پشتیبانی از تبدیل ایمن UTF-8، ASCII و ISO-8859-1
- `MailBuilder`：ساز پیام RFC 5322، با پشتیبانی از `from`، `to`، `cc`، `subject`، `date`، `message_id`، `reply_to`، `references`، `received`، `header`، `body_text` و `finish`
- `DotStuffer`：ماشین حالت دوبرابر‌سازی نقطه در SMTP، ارائه‌دهنده‌ی `new`، `push` و `finish`
- `DotUnstuffer`：ماشین حالت رفع دوبرابر‌سازی نقطه در SMTP، ارائه‌دهنده‌ی `new` و `push`، با بازگشت `DotStep` که نشان‌دهنده‌ی پایان و تعداد بایت مصرف‌شده است
- `Error`：مجموعه‌ی خطا، شامل `HeaderTooLarge`، `HeaderLineTooLong`، `MaxNestDepth`، `CrlfInjection`، `MalformedHeader`، `MalformedMime` و `InvalidDotStream`
