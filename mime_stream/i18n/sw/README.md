# mime_stream

Changanuzi cha mtiririko cha safari moja cha RFC 5322 na MIME, jenereta ya ujumbe na mashine ya hali ya uwazi wa nukta ya SMTP.

Imelenga mchakato wa kupokea, kuainisha na kuelekeza barua pepe; bila kutumia reguli, inachanganua maneno yaliyosimbwa, inachanganua mtiririko kwenye mipaka yoyote ya baiti, inabainisha ofseti halisi za viambatisho, inazuia kuingizwa kwa vichwa na kutoa matokeo ya kuzidisha nukta.

## Sifa

- Mashine ya hali yenye ukomo ya mtiririko wa safari moja, inayounga mkono kuingizwa kwa data katika vipande vya baiti yoyote, matokeo yakiwa yanalingana na uchanganuzi wa kifurio chote
- Inachota viwianishi vya kavu, idadi ya mizunguko na muhtasari wa maandishi safi; muhtasari hukatwa kwa usalama kwenye mipaka ya herufi za UTF-8
- Inarekodi kwa usahihi vipindi vya kuanzia na kufikia vya viambatisho vya `multipart` vya viwango kadhaa ndani ya mtiririko halisi wa baiti, bila kuhifadhi maudhui ya viambatisho
- Inazuia kwa ukali vichwa virefu kupita kiasi, jumla ya baiti za vichwa zilizopita kikomo na kina cha kujirusha kilichopita kiasi
- Inachanganua maneno yaliyosimbwa ya RFC 2047 bila reguli, ikiunga mkono Base64, Quoted-Printable na kukusanya nafasi kati ya maneno yanayofuatana
- Jenereta ya ujumbe wa RFC 5322 uliokidhi viwango, inayozuia kuingizwa kwa CRLF katika majina na thamani za vichwa
- Mashine ya hali ya SMTP RFC 5321 isiyo na ugawaji wa kumbukumbu ya kuzidisha na kutoa matokeo ya nukta, ikirudisha kwa usahihi idadi ya baiti zilizotumiwa

## Mfano wa matumizi

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Jenga ujumbe wa RFC 5322 uliokidhi viwango
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Ingiza kwa mtiririko katika vipande vidogo kwenye changanuzi
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Changanua maneno yaliyosimbwa ya RFC 2047 kando
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Fanya safari ya kwenda na kurudi ya kuzidisha na kutoa matokeo ya nukta za SMTP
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

## Maelezo ya kiolesura

- `ParserCfg`: usanidi wa vikomo vya uchanganuzi wa mtiririko, unaojumuisha `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` na `max_snippet_byte`
- `MimeParser`: mashine ya hali ya uchanganuzi wa mtiririko, inayotoa `new`, `feed` na `finish`
- `ParsedMail`: matokeo ya uchanganuzi, yaliyomo `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` na `attachment_li`
- `AttachmentMeta`: metadeta ya kiambatisho, inayojumuisha `part_idx`, `file_name`, `content_type`, `disposition`, `offset` na `len`
- `decode_rfc2047`: dekodi bila regex ya maneno ya kode RFC 2047, inaruhusu mabadiliko salama ya UTF-8, ASCII na ISO-8859-1
- `MailBuilder`: kizidisho cha ujumbe wa RFC 5322, inaruhusu `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` na `finish`
- `DotStuffer`: mashini ya hali ya kupanda nukta za SMTP, inayotoa `new`, `push`, `finish`
- `DotUnstuffer`: mashini ya hali ya kupunguza nukta za ziada za SMTP, inayotoa `new`, `push`, inarudisha `DotStep` inayoelekeza ikiwa imeshaisha na idadi ya baiti zilizotumika
- `Error`: enum ya hitilafu, inajumuisha `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` na `InvalidDotStream`
