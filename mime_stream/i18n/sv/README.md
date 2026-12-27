# mime_stream

Enkelpass strömbaserad RFC 5322- och MIME-parser, meddelandebyggare och SMTP-punktopac tillståndsmaskin.

Inriktad på mottagning, indexering och leverans av e-post; avkodar kodade ord utan regulara uttryck, strömbaserad parsning över valfria bytegränser, positionering av bilagors ursprungliga offset, skydd mot injektion i huvuden samt dubbelning och undanparning av punkter.

## Funktioner

- Enkelpass strömbaserad ändlig tillståndsmaskin som stöder inmatning i valfria byteblock med output identisk med parsning av hela paketet
- Extraherar kuvertfält, mottagna-huvudräknare och ren text-sammanfattning, där sammanfattningen trunkeras säkert vid UTF-8-teckengränser
- Registrerar exakt start- och slutintervall för flernivå-`multipart`-bilagor i den ursprungliga byteströmmen utan att cacha bilagornas innehåll
- Blockerar strikt överlånga enskilda huvudrader, totala huvudbytesgräns och för djup nästlingsnivå
- Avkodar RFC 2047-kodade ord utan regulara uttryck, med stöd för Base64, Quoted-Printable och sammanfogning av blanksteg mellan intilliggande ord
- Standardiserad RFC 5322-meddelandebyggare som blockerar CRLF-injektion i huvudnamn och huvudvärden
- Allokeringfri SMTP RFC 5321 tillståndsmaskin för punktdubbelning och undanparning som exakt returnerar antalet konsumerade bytes

## Användningsexempel

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Bygg ett standardkompliant RFC 5322-meddelande
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Mata in i parsern strömbaserat i små block
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Avkoda RFC 2047-kodade ord separat
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Dubbla och undanpara punkter för SMTP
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

## Gränssnittsbeskrivning

- `ParserCfg`: Konfiguration för strömparsningens gränser, inklusive `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` och `max_snippet_byte`
- `MimeParser`: Strömparsningens tillståndsmaskin, med `new`, `feed` och `finish`
- `ParsedMail`: Parsningsresultat, inklusive `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` och `attachment_li`
- `AttachmentMeta`: Bilagmetadata, inklusive `part_idx`, `file_name`, `content_type`, `disposition`, `offset` och `len`
- `decode_rfc2047`: Avkodar RFC 2047-kodade ord utan regulara uttryck, med säker konvertering för UTF-8, ASCII och ISO-8859-1
- `MailBuilder`: RFC 5322-meddelandebyggare, med stöd för `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` och `finish`
- `DotStuffer`: Tillståndsmaskin för SMTP-punktdubbelning, med `new`, `push` och `finish`
- `DotUnstuffer`: Tillståndsmaskin för SMTP-punkt-undanparning, med `new` och `push`, returnerar `DotStep` som indikerar om strömmen avslutats samt antalet konsumerade bytes
- `Error`: Feluppräkning som omfattar `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` och `InvalidDotStream`
