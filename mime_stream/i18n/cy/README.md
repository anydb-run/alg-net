# mime_stream

Parser llif un-pass RFC 5322 a MIME, adeiladwr negeseuon, a mecsin cyflwr tryloyr ar gyfer dyblu a dileu pwyntiau SMTP。

Ar gyfer llwybr derbyn, mynegi a chydarparu e-byst; datgodiad geiriau wedi'u codio heb reoleuadau mympwyol, parsiad llifol ar unrhyw ymylon baitiau, lleoliad symudiad gwreiddiol atodiadau, amddiffyniad rhag mewnosod penodau a dyblu a dileu pwyntiau。

## Nodweddion

- Mecsin cyflwr cyfyngedig llif un-pass, yn cefnogi bwydo darnau o unrhyw faint o baitiau, gyda allbynn sy'n gyson â pharsiad y pecyn cyfan
- Yn echdynnu ffeilddiau'r amlwg, cyfrif cylcho
- Cofnodi'n fanwl gyfandir dechrau ac arwrando atifediadau `multipart` lluos-leibell yn y llif bythgynharol gwreiddiol, heb storio corff yr atifediad mewn sbwythiad
- Rhwystro'n llym penawd sengl gormod o hyd, terfyn bythgynharol benawdau cyffredinol, a nymlu gormod yn ddwfn
- Datgodi geiriau codiad RFC 2047 heb ddim regex, gyda chefnogaen Base64, Quoted-Printable a phlygu gwavod rhwng geiriau cyfannol
- Adeiladwr neges RFC 5322 safonol, rhwystro mewnosod CRLF enw a gwerth penawd
- Peiriant cyflwr dyblu a dad-ddyblu pwyntiau SMTP RFC 5321 heb alaw, yn dychwelyd yn fanwl nifer y beitiau a ddefnyddiwyd

## Arddangos defnydd

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Adeiladu neges RFC 5322 safonol
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Bwydo'r dadansoddwr yn llifol mewn darnau bach
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Dadgodio geiri cod RFC 2047 ar wahân
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Cylchred dyblu a dad-ddyblu pwyntiau SMTP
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

## Disgrifiad o'r rhyngwyneb

- `ParserCfg`: gosodiadau terfynau dadansoddi llifol, gan gynnwys `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` a `max_snippet_byte`
- `MimeParser`: peiriant cyflwr dadansoddi llifol, yn darparu `new`, `feed`, `finish`
- `ParsedMail`: canlyniad dadansoddi, gan gynnwys `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` a `attachment_li`
- `AttachmentMeta`: metaddata atodiad, gan gynnwys `part_idx`, `file_name`, `content_type`, `disposition`, `offset` a `len`
- `decode_rfc2047`: dadgodio geiri cod RFC 2047 heb regex, gyda throsglwyddiad diogel rhwng UTF-8, ASCII ac ISO-8859-1
- `MailBuilder`: adeiladwr neges RFC 5322, yn cefnogi `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` a `finish`
- `DotStuffer`: peiriant cyflwr dyblu pwyntiau SMTP, yn darparu `new`, `push`, `finish`
- `DotUnstuffer`: peiriant cyflwr dad-ddyblu pwyntiau SMTP, yn darparu `new`, `push`, yn dychwelyd `DotStep` i ddangos a yw wedi gorffen a nifer y beitiau a ddefnyddiwyd
- `Error`: enum o gamgymeriadau, gan gynnwys `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` a `InvalidDotStream`
