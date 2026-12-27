# mime_stream

شیکەرەوەی ڕەوتی یەک‌پەڕی RFC 5322 و MIME، دروستکەری پاکێت، و ماشێنی دۆخی شەفافیی خاڵی SMTP.

بۆ زنجیرەی وەرگرتن، پێوەرکردن و گەیاندنی ئیمەیڵ؛ بەبێ ڕێکگۆڕێک، کۆدکردنەوەی وشە کۆدکراوەکان، شیکردنەوەی ڕەوتی لە هەر سنوورێکی بایتەوە، دیاریکردنی شوێنی ڕەسەنی پاشکۆکان، پاراستن لە تێخستنی سەردێڕ، و دوولکەکردن و لابردنی دووبارەکانی خاڵ جێبەجێ دەکات.

## تایبەتمەندییەکان

- ماشێنی دۆخی سنوورداری ڕەوتی یەک‌پەڕی، کە پشتگیری لە خواردنی پارچە بایتەکان لە هەر سنوورێک دەکات؛ دەرئەنجامەکەی هاوشێوەی شیکردنەوەی پاکێتی تەواوە.
- مەیدانەکانی پاکێتی، ژماردنی خول و پوختەی دەقی سادە دەردەهێنێت؛ پوختەکە بەپێی سنووری کاراکتەرەکانی UTF-8 بە سەلامەتی کورت دەکرێتەوە.
- بە وردی ماوەی دەستپێک و کۆتایی پاشکۆکانی چەندئاستی `multipart` لە ڕەوتی بایتی ڕەسەندا تۆمار دەکات، بەبێ کاشکردنی ناوەڕۆکی پاشکۆ.
- بە توندی ڕێگری دەکات لە سەردێڕی تاکە زۆر درێژ، تێپەڕینی سنووری گشتیی بایتەکانی سەردێڕ، و ناوچەپێکردنی زۆر قووڵ.
- کۆدکردنەوەی وشە کۆدکراوەکانی RFC 2047 بەبێ ڕێکگۆڕێک، پشتگیری لە Base64، Quoted-Printable و یەکخستنی بۆشایی نێوان وشە دراوسێکان دەکات.
- دروستکەری پاکێتی ستانداردی RFC 5322، ڕێگری دەکات لە تێخستنی CRLF لە ناوی سەردێڕ و بەهاکەیدا.
- ماشێنی دۆخی بێ‌تەرخانکردن بۆ دوولکەکردن و لابردنی دووبارەکانی خاڵ لە SMTP RFC 5321، ژمارەی بایتە بەکارهاتووەکان بە وردی دەگەڕێنێتەوە.

## نموونەی بەکارهێنان

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // دروستکردنی پاکێتێکی ستانداردی RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // خواردنی ڕەوتی بەشە بچووکەکان بۆ شیکەرەوەکە
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // کۆدکردنەوەی سەربەخۆی وشە کۆدکراوەکانی RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // دوولکەکردن و لابردنی دووبارەکانی خاڵ لە SMTP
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

## ڕوونکردنەوەی ڕووکارەکان

- `ParserCfg`：ڕێکخستنی سنوورەکانی شیکردنەوەی ڕەوتی، کە `max_header_line_byte`، `max_header_total_byte`، `max_nest_depth` و `max_snippet_byte` لەخۆ دەگرێت
- `MimeParser`：ماشێنی دۆخی شیکردنەوەی ڕەوتی، کە `new`، `feed` و `finish` دابین دەکات
- `ParsedMail`：ئەنجامی شیکردنەوە، کە `from`، `to_li`، `cc_li`، `subject`، `date`، `message_id`، `in_reply_to`، `auto_submitted`، `received_cnt`، `snippet` و `attachment_li` لەخۆ دەگرێت
- `AttachmentMeta`：مێتاداتای پاشکۆ، کە `part_idx`، `file_name`، `content_type`، `disposition`، `offset` و `len` لەخۆ دەگرێت
- `decode_rfc2047`：کۆدکردنەوەی وشە کۆدکراوەکانی RFC 2047 بەبێ ڕێکگۆڕێک، پشتگیری لە گۆڕینی پارێزراوی UTF-8، ASCII و ISO-8859-1 دەکات
- `MailBuilder`：دروستکەری پاکێتی RFC 5322، کە پشتگیری لە `from`، `to`، `cc`، `subject`، `date`، `message_id`، `reply_to`، `references`، `received`، `header`، `body_text` و `finish` دەکات
- `DotStuffer`：ماشێنی دۆخی دوولکەکردنی خاڵی SMTP، کە `new`، `push` و `finish` دابین دەکات
- `DotUnstuffer`：ماشێنی دۆخی لابردنی دووبارەکانی خاڵی SMTP، کە `new` و `push` دابین دەکات و `DotStep` دەگەڕێنێتەوە بۆ نیشاندانی ئایا کۆتایی هاتووە و ژمارەی بایتە بەکارهاتووەکان
- `Error`：هەڵبژاردەی هەڵە، کە `HeaderTooLarge`، `HeaderLineTooLong`، `MaxNestDepth`، `CrlfInjection`، `MalformedHeader`، `MalformedMime` و `InvalidDotStream` لەخۆ دەگرێت
