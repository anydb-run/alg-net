# mime_stream

بىر قېتىملىق ئېقىنلىق RFC 5322 ۋە MIME تەھلىللىگۈچى، خەت-ئەندىزە قۇرغۇچى ۋە SMTP نۇقتا شەپەفلىك ھالەت ماشىنىسى.

خەت قوبۇل قىلىش، ئىندېكسلاش ۋە يەتكۈزۈش زەنجىرىگە يۆنىلىپ، نۆل رېگۇلار ئىپادە بىلەن كودلانغان سۆزلەرنى ئېچىش، خالىغان بايت چېگرىسىدا ئېقىنلىق تەھلىل، قوشۇمچە ھۆججەتنىڭ ئەسلى يۆتكىلىش ئورنىنى تېپىش، باش قىسمىغا كىرگۈزۈشنىڭ ئالدىنى ئېلىش ۋە نۇقتىنى قوشلاشتۇرۇپ تەكرارنى يۆلتىشنى ئەمەلگە ئاشۇرىدۇ.

## ئالاھىدىلىكلەر

- بىر قېتىملىق ئېقىنلىق چەكلىك ھالەت ماشىنىسى، خالىغان بايت بۆلىكىنى ئېقىن قىلىپ كىرگۈزۈشنى قوللايدۇ؛ چىقىرىش نەتىجىسى پۈتۈن بۇلۇڭنى تەھلىل قىلىش نەتىجىسى بىلەن بىردەك.
- تومپان مەيدانلىرىنى، ئايلىنىش سانىنى ۋە ساددا تېكىست خۇلاسىسىنى ئايرىپ چىقىرىدۇ؛ خۇلاسە UTF-8 خەت چېگرىسى بويىچە بىخەتەر قىسقارتىلىدۇ.
- كۆپ قاتلاملىق `multipart` قوشۇ
- قاتتىق توسقۇنلۇق قىلىدۇ: ئۇزۇنلۇقى چېكىدىن ئېشىپ كەتكەن يەككە باش تۈركۈم، ئومۇمىي باش تۈركۈم بايت يۇقىرى چەكچىسى ۋە چوڭقۇرلۇقى چېكىدىن ئېشىپ كەتكەن قەۋەتلەشتۈرۈش
- نۆل رېگۇلارلىق RFC 2047 كودلانغان سۆز دېكودلاش، Base64، Quoted-Printable ۋە يېنىدىكى سۆزلەرنىڭ بوشلۇق بىرلەشتۈرۈشىنى قوللايدۇ
- نورمال RFC 5322 خەتنامە قۇرغۇچىسى، باش نامى ۋە باش قىممىتىدىكى CRLF قىستۇرۇلۇشىنى توسىدۇ
- نۆل ئاجرىتىش SMTP RFC 5321 نۇقتا قوشلاشتۇرۇش ۋە تەكرارلىنىشتىن ساقلاش ھالەت ماشىنىسى، ئىشلىتىلگەن بايت سانىنى توغرا قايتۇرىدۇ

## ئىشلىتىش كۆرسىتىشى

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // نورمال RFC 5322 خەتنامە قۇرۇش
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // كىچىك بۆلەك شەكلىدە ئېقىم بويىچە تەھلىللىگۈچكە يەتكۈزۈش
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 كودلانغان سۆزلەرنى مۇستەقىل دېكودلاش
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP نۇقتا قوشلاشتۇرۇش ۋە تەكرارلىنىشتىن ساقلاشنىڭ ئالما-ئۆزى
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

## ئارايۈز چۈشەندۈرۈشى

- `ParserCfg`: ئېقىم تەھلىلنىڭ يۇقىرى چېكى تەڭشەكلى بولۇپ، `max_header_line_byte`، `max_header_total_byte`، `max_nest_depth` ۋە `max_snippet_byte` نى ئۆز ئىچىگە ئالىدۇ
- `MimeParser`: ئېقىم تەھلىل ھالەت ماشىنىسى بولۇپ، `new`، `feed` ۋە `finish` نى تەمىنلەيدۇ
- `ParsedMail`: تەھلىل نەتىجىسى بولۇپ، `from`، `to_li`، `cc_li`، `subject`، `date`، `message_id`، `in_reply_to`، `auto_submitted`، `received_cnt`، `snippet` ۋە `attachment_li` نى ئۆز ئىچىگە ئالىدۇ
- `AttachmentMeta`: قوشۇمچە ھۆججەت مېتا سانلىق مەلۇماتى بولۇپ، `part_idx`، `file_name`، `content_type`، `disposition`، `offset` ۋە `len` نى ئۆز ئىچىگە ئالىدۇ
- `decode_rfc2047`: نۆل رېگۇلارلىق RFC 2047 كودلانغان سۆز دېكودلاش، UTF-8، ASCII ۋە ISO-8859-1 نى بىخەتەر ئايلاندۇرۇشنى قوللايدۇ
- `MailBuilder`: RFC 5322 خەتنامە قۇرغۇچىسى بولۇپ، `from`، `to`، `cc`، `subject`، `date`، `message_id`، `reply_to`، `references`، `received`، `header`، `body_text` ۋە `finish` نى قوللايدۇ
- `DotStuffer`: SMTP نۇقتا قوشلاشتۇرۇش ھالەت ماشىنىسى بولۇپ، `new`، `push` ۋە `finish` نى تەمىنلەيدۇ
- `DotUnstuffer`: SMTP نۇقتا تەكرارلىنىشتىن ساقلاش ھالەت ماشىنىسى بولۇپ، `new` ۋە `push` نى تەمىنلەيدۇ، `DotStep` قايتۇرۇپ تۈگىگەن-تۈگىمىگەنلىكىنى ۋە ئىشلىتىلگەن بايت سانىنى كۆرسىتىدۇ
- `Error`: خاتالىق تۈرلەندۈرۈشى بولۇپ، `HeaderTooLarge`، `HeaderLineTooLong`، `MaxNestDepth`، `CrlfInjection`، `MalformedHeader`، `MalformedMime` ۋە `InvalidDotStream` نى ئۆز ئىچىگە
