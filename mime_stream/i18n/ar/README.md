# mime_stream

محلِّل ومُنشِّئ تدفقي بمرحلة واحدة لرسائل RFC 5322 وMIME، وآلة حالات شفافية النقاط لبروتوكول SMTP.

مُوجَّه لمسار استلام البريد وفهرسته وتسليمه، ويُنفِّذ فكَّ ترميز الكلمات المشفَّرة بصفر تعبيرات نمطية، وتحليلًا تدفقيًا عند أي حدود بايتات، وتحديد الإزاحات الأصلية للمرفقات، وحماية من حقن الرؤوس، وإزالة تكرار النقاط عبر مضاعفتها.

## الميزات

- آلة حالات محدودة تعمل بمرحلة واحدة وتدفقيًا، وتدعم تغذية المدخلات على شكل كتل بايتات عشوائية، مع إخراج متطابق مع تحليل الحزمة الكاملة
- استخراج حقول الظرف، وعدّ الحلقات، وتوليد ملخص نصي عادي يُقتطع بأمان عند حدود أحرف UTF-8
- تسجيل دقيق لنطاقات البداية والنهاية للمرفقات متعددة المستويات من نوع `multipart` داخل تدفق البايتات الأصلي، من دون تخزين نص المرفق مؤقتًا
- اعتراض صارم للرؤوس الفردية الطويلة جدًا، وتجاوز الحد الأقصى لبايتات الرؤوس الإجمالية، والتداخل المفرط
- فكّ ترميز كلمات RFC 2047 المشفَّرة بصفر تعبيرات نمطية، مع دعم Base64 وQuoted-Printable وطَيّ المسافات بين الكلمات المتجاورة
- مُنشِّئ مُعاير لرسائل RFC 5322، يعترض حقن CRLF في أسماء الرؤوس وقيمها
- آلة حالات لمضاعفة نقاط SMTP وإزالة تكرارها وفق RFC 5321، تعمل من دون تخصيص ذاكرة وتُرجع بدقة عدد البايتات المستهلَكة

## عرض للاستخدام

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // إنشاء رسالة RFC 5322 مُعايرة
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // تغذية المحلِّل بالتدفق على شكل كتل صغيرة
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // فكّ ترميز كلمات RFC 2047 المشفَّرة بشكل مستقل
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // مضاعفة نقاط SMTP وإزالة تكرارها ذهابًا وإيابًا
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

## وصف الواجهات

- `ParserCfg`: إعدادات حدود التحليل التدفقي، وتشمل `max_header_line_byte` و`max_header_total_byte` و`max_nest_depth` و`max_snippet_byte`
- `MimeParser`: آلة حالات للتحليل التدفقي، وتوفر `new` و`feed` و`finish`
- `ParsedMail`: نتيجة التحليل، وتشمل `from` و`to_li` و`cc_li` و`subject` و`date` و`message_id` و`in_reply_to` و`auto_submitted` و`received_cnt` و`snippet` و`attachment_li`
- `AttachmentMeta`: بيانات وصفية للمرفق، وتشمل `part_idx` و`file_name` و`content_type` و`disposition` و`offset` و`len`
- `decode_rfc2047`: فكّ ترميز كلمات RFC 2047 المشفَّرة بصفر تعبيرات نمطية، مع دعم التحويل الآمن إلى UTF-8 وASCII وISO-8859-1
- `MailBuilder`: مُنشِّئ لرسائل RFC 5322، ويدعم `from` و`to` و`cc` و`subject` و`date` و`message_id` و`reply_to` و`references` و`received` و`header` و`body_text` و`finish`
- `DotStuffer`: آلة حالات لمضاعفة نقاط SMTP، وتوفر `new` و`push` و`finish`
- `DotUnstuffer`: آلة حالات لإزالة تكرار نقاط SMTP، وتوفر `new` و`push`، وتُرجع `DotStep` للإشارة إلى ما إذا اكتملت العملية وعدد البايتات المستهلَكة
- `Error`: تعداد للأخطاء، يشمل `HeaderTooLarge` و`HeaderLineTooLong` و`MaxNestDepth` و`CrlfInjection` و`MalformedHeader` و`MalformedMime` و`InvalidDotStream`
