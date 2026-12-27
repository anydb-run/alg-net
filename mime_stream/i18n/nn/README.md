# mime_stream

Éinpass-strømbasert RFC 5322- og MIME-parser, meldingskonstruktør og SMTP-punktdupliseringstilstandsmaskin.

Retta mot mottaks-, indekserings- og leveringskjeda for e-post: avkoding av kodeord utan regulære uttrykk, strømparsing ved vilkårlege bytegrenser, lokalisering av opphavleg offset for vedlegg, vern mot hovudfeltinjising og punktduplikatfjerning.

## Funksjonar

- Éinpass-strømbasert endeleg tilstandsmaskin som støttar innmating i vilkårlege byteblokker, med resultat som samsvarer med parsing av heile pakken
- Hentar ut konvoluttfelt, løypteljing og rein tekst-sammendrag; sammendra blir trygt avkorta ved UTF-8-teikngrenser
- Registrerer nøyaktig start- og sluttintervalla for fleirnivå-`multipart`-vedlegg i den opphavlege bytestraumen, utan å bukre vedleggsinnhaldet
- Blokkerer strengt overlange enkelt hovudlinjer, overskriding av samla hovudbytegrense og for djup nesting
- Avkoding av RFC 2047-kodeord utan regulære uttrykk, med støtte for Base64, Quoted-Printable og samanfolding av kvitrom mellom tilstøytande kodeord
- Standardisert RFC 5322-meldingskonstruktør som blokkerer CRLF-injisering i hovudfelt og hovudverdiar
- Allokingsfri SMTP-statusmaskin for RFC 5321-punktduplisering og -duplikatfjerning, som nøyaktig returnerer talet på konsumerte byte

## Brukardøme

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Konstruer ein standard RFC 5322-melding
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Mata parseren strømbasert i små blokker
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Avkod RFC 2047-kodeord separat
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP-punktduplisering og -duplikatfjerning fram og tilbake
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

## Grensesnittsskildring

- `ParserCfg`: Konfigurasjon for grenser ved strømparsing, inneheld `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` og `max_snippet_byte`
- `MimeParser`: Strømparsingstilstandsmaskin, med `new`, `feed` og `finish`
- `ParsedMail`: Paseresultat, inneheld `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` og `attachment_li`
- `AttachmentMeta`: Vedleggmetadata, inneheld `part_idx`, `file_name`, `content_type`, `disposition`, `offset` og `len`
- `decode_rfc2047`: Avkoding av RFC 2047-kodeord utan regulære uttrykk, med trygg konvertering mellom UTF-8, ASCII og ISO-8859-1
- `MailBuilder`: RFC 5322-meldingskonstruktør, med støtte for `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` og `finish`
- `DotStuffer`: SMTP-punktdupliseringstilstandsmaskin, med `new`, `push` og `finish`
- `DotUnstuffer`: SMTP-punktduplikatfjerningstilstandsmaskin, med `new` og `push`, returnerer `DotStep` som viser om slutt er nådd og kor mange byte som er konsumerte
- `Error`: Feilenummer, dekkjer `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` og `InvalidDotStream`
