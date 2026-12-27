# mime_stream

Enkeltpass-strømparser for RFC 5322 og MIME, meldingskonstruktør og SMTP-punktumsentransparens tilstandsmaskin.

Rettet mot mottaks-, indekserings- og leveringsleddet for e-post. Implementerer kodeorddekoding uten regulære uttrykk, strømparsing over vilkårlige bytegrenser, lokalisering av vedlegg ved opprinnelig forskyvning, beskyttelse mot hodinjisering og punktumdobling/fjerning av duplikater.

## Funksjoner

- Enkeltpass-strømbasert endelig tilstandsmaskin som støtter innmating i vilkårlige byteblokker; utdata identisk med helhetspakke-parsing
- Henter ut konvoluttfelt, Received-count og ren tekst-sammendrag; sammendrag avkortes trygt ved UTF-8-tegngrenser
- Registrerer nøyaktig start- og sluttintervallene for vedlegg på flere `multipart`-nivåer i den opprinnelige bytestrømmen, uten å hurtigbuffre vedleggets hovedinnhold
- Blokkerer strengt individuelle hoder som er for lange, overskridelse av den totale hodestørrelsens bytegrense og for dype nøstinger
- Dekoding av RFC 2047-kodeord uten regulære uttrykk, med støtte for Base64, Quoted-Printable og sammenfolding av mellomrom mellom tilstøtende ord
- Standardisert RFC 5322-meldingskonstruktør som blokkerer CRLF-injisering i hodenavn og hodeverdier
- Allokasjonsfri SMTP RFC 5321-tilstandsmaskin for punktumdobling og fjerning av duplikater, som nøyaktig returnerer antallet konsumerte byte

## Brukseksempel

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Konstruer en standardisert RFC 5322-melding
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Mat parseren som en strøm av små blokker
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Dekod RFC 2047-kodeord separat
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP-punktumdobling og fjerning av duplikater frem og tilbake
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

## Grensesnittbeskrivelse

- `ParserCfg`: Konfigurasjon for grenser ved strømparsing, inkludert `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` og `max_snippet_byte`
- `MimeParser`: Tilstandsmaskin for strømparsing som tilbyr `new`, `feed` og `finish`
- `ParsedMail`: Resultatet av parsingen, inkludert `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` og `attachment_li`
- `AttachmentMeta`: Metadata om vedlegg, inkludert `part_idx`, `file_name`, `content_type`, `disposition`, `offset` og `len`
- `decode_rfc2047`: Dekoding av RFC 2047-kodeord uten regulære uttrykk, med trygg konvertering mellom UTF-8, ASCII og ISO-8859-1
- `MailBuilder`: Konstruktør for RFC 5322-meldinger som støtter `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` og `finish`
- `DotStuffer`: Tilstandsmaskin for SMTP-punktumdobling som tilbyr `new`, `push` og `finish`
- `DotUnstuffer`: Tilstandsmaskin for SMTP-fjerning av duplikater av punktum som tilbyr `new` og `push` og returnerer en `DotStep` som angir om prosessen er fullført samt antallet konsumerte byte
- `Error`: Feilenummer som dekker `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` og `InvalidDotStream`
