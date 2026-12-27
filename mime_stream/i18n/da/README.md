# mime_stream

Enåbent, strømbaseret RFC 5322- og MIME-parser, meddelelseskonstruktør og SMTP-punktgennemsigtig tilstandsmaskine.

Retarget mod e-mailmodtagelse, indeksering og leveringskæde: nul regulære udtryk til afkodning af kodede ord, strømbaseret parsning ved vilkårlige bytegrænser, lokalisering af vedhæftede filers oprindelige offset, beskyttelse mod headerinjektion samt punktfordobling og duplikatfjernelse.

## Funktioner

- Enåbent, strømbaseret endelig tilstandsmaskine, der understøtter indlæsning i vilkårlige byteblokke, med output identisk med hel pakkeparsning
- Udtrækning af konvolutfelter, cykustælling og ren tekst-sammendrag, hvor sammendraget afkortes sikkert ved UTF-8-tegnegrænser
- Præcis registrering af start- og slutintervaller for `multipart`-vedhæftede filer i flere niveauer i den oprindelige bytestrøm, uden at cachere vedhæftede filers indhold
- Streng blokering af for lange enkeltheaders, overskridelse af den samlede headerbytegrænse og for dyb indlejring
- Nul regulære udtryk til afkodning af RFC 2047-kodede ord, med understøttelse af Base64, Quoted-Printable og sammenføjning af blanke tegn mellem tilstødende ord
- Standardiseret RFC 5322-meddelelseskonstruktør, der blokerer CRLF-injektion i headernavne og headerværdier
- En nul-allokerende SMTP RFC 5321-tilstandsmaskine til punktfordobling og duplikatfjernelse, der præcist returnerer antallet af forbrugte bytes

## Brugsdemonstration

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Konstruer en standardiseret RFC 5322-meddelelse
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Indlæs strømbaseret i små blokke til parseren
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Afkod RFC 2047-kodede ord separat
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP-punktfordobling og duplikatfjernelse frem og tilbage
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

## Grænsefladebeskrivelse

- `ParserCfg`: Konfiguration af grænser for strømbaseret parsning, herunder `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` og `max_snippet_byte`
- `MimeParser`: Strømbaseret parsningstilstandsmaskine, der tilbyder `new`, `feed` og `finish`
- `ParsedMail`: Parsningsresultat, der indeholder `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` og `attachment_li`
- `AttachmentMeta`: Metadata om vedhæftede filer, der indeholder `part_idx`, `file_name`, `content_type`, `disposition`, `offset` og `len`
- `decode_rfc2047`: Nul-regulær afkodning af RFC 2047-kodede ord, med sikker konvertering til UTF-8, ASCII og ISO-8859-1
- `MailBuilder`: RFC 5322-meddelelseskonstruktør, der understøtter `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` og `finish`
- `DotStuffer`: SMTP-tilstandsmaskine til punktfordobling, der tilbyder `new`, `push` og `finish`
- `DotUnstuffer`: SMTP-tilstandsmaskine til duplikatfjernelse, der tilbyder `new` og `push` og returnerer en `DotStep`, som angiver, om processen er afsluttet, samt antallet af forbrugte bytes
- `Error`: Fejlfortegnelse, der omfatter `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` og `InvalidDotStream`
