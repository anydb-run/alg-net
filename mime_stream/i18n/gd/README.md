# mime_stream

Anailisiche, cruthaiche agus inneal-staid puingean SMTP gun atharrachadh, aon-turas sruthach airson RFC 5322 is MIME.

Airson slàn-lùb ghabhail, clàraidh is lìbhrigidh puist-d: de-chòdachadh fhaclan gun rèiteachadh-riaghailt, anailis sruthach aig crìochan bhith sam bith, suidheachadh iomall thùsail nam ceangailtean, dìon an aghaidh cur-innleachd cheannan is dùbladh is dì-ath-aithneachadh puingean.

## Feartan

- Inneal-staid cuibhrichte aon-turasach sruthach, a ghabhas bloighean de bhith sam bith, a' toileachadh toradh co-ionann ri anailis air a' phacaid iomlan
- Seòlaidhean an soidhne, cunntadh cearcallach is geàrr-chunntas teacsa lom, le gearradh sàbhailte aig crìochan charactaran UTF-8
- Clàradh mionaideach air raointean tòiseachaidh is crìochnachaidh ceangailtean `multipart` ioma-ìre anns an sruth bhith thùsail, gun chorp nam ceangailtean a chumail san tasgadh
- Bacadh teann air ceannan fa leth ro fhada, air uachdaran iomalan cheannan is air nestadh ro dhomhainn
- De-chòdachadh fhaclan RFC 2047 gun rèiteachadh-riaghailt, le taic do Base64, Quoted-Printable is fillidh spàs eadar fhaclan ri taobh a chèile
- Cruthaiche puist RFC 5322 a rèir nan riaghailtean, a' bacadh cur-innleachd CRLF ann an ainmean is luachan cheannan
- Inneal-staid SMTP RFC 5321 airson dùbladh is dì-ath-aithneachadh puingean gun tasgadh, a' tilleadh àireamh mionaideach nam bith a chaidh a chleachdadh

## Demo cleachdaidh

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Cruthaich post RFC 5322 a rèir nan riaghailtean
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Biadhaich an t-anailisiche ann am bloighean beaga sruthach
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // De-chòdaich faclan RFC 2047 fa leth
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Tursan dùbladh is dì-ath-aithneachaidh puingean SMTP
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

## Mìneachadh nan eadar-aghaidhean

- `ParserCfg`: Suidheachadh uachdaran anailis sruthach, a' gabhail a-steach `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` is `max_snippet_byte`
- `MimeParser`: Inneal-staid airson anailis sruthach, a' solarachadh `new`, `feed` is `finish`
- `ParsedMail`: Toradh anailis, a' gabhail a-steach `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` is `attachment_li`
- `AttachmentMeta`: Mèta-dàta ceangailte, a' gabhail a-steach `part_idx`, `file_name`, `content_type`, `disposition`, `offset` is `len`
- `decode_rfc2047`: De-chòdachadh gun rèiteachadh-riaghailt air faclan RFC 2047, le taic do thionndaidhean sàbhailte eadar UTF-8, ASCII is ISO-8859-1
- `MailBuilder`: Cruthaiche puist RFC 5322, a' taicneachadh `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` is `finish`
- `DotStuffer`: Inneal-staid airson dùbladh puingean SMTP, a' solarachadh `new`, `push` is `finish`
- `DotUnstuffer`: Inneal-staid airson dì-ath-aithneachadh puingean SMTP, a' solarachadh `new` is `push`, a' tilleadh `DotStep` a sheallas an deach crìoch a ruighinn is àireamh nam bith a chaidh a chleachdadh
- `Error`: Enumaradh mearachdan, a' gabhail a-steach `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` is `InvalidDotStream`
