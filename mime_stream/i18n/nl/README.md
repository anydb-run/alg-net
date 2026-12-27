# mime_stream

Eenmalige stroom-RFC 5322- en MIME-parser, berichtconstructor en SMTP-punttransparante toestandsmachine.

Gericht op de e-mailontvangst-, -indexerings- en -bezorgingsketen; realiseert zonder reguliere expressies decodering van gecodeerde woorden, stroomparsing op willekeurige bytegrenzen, lokalisatie van de oorspronkelijke offset van bijlagen, bescherming tegen headerinjectie en deduplicatie van verdubbelde punten.

## Kenmerken

- Eenmalige stroom-toestandsmachine met ondersteuning voor invoer in willekeurige byteblokken, met output identiek aan die van een volledige pakketparsing
- Extraheert envelopvelden, telt cycli en genereert een platte-tekstsamenvatting; de samenvatting wordt veilig afgekapt op UTF-8-teken grenzen
- Noteert nauwkeurig de begin- en eindintervallen van meerlagige `multipart`-bijlagen in de oorspronkelijke byteflow, zonder de bijlageninhoud te cachen
- Blokkeert strikt te lange enkele headers, overschrijding van de totale headerbyte-limiet en te diepe nesting
- Decodeert RFC 2047-gecodeerde woorden zonder reguliere expressies, met ondersteuning voor Base64, Quoted-Printable en het samenvoegen van aangrenzende woorden met witruimte
- RFC 5322-conforme berichtconstructor die CRLF-injectie in headernamen en -waarden blokkeert
- Een zero-allocation SMTP RFC 5321-toestandsmachine voor het verdubbelen en dedupliceren van punten, die nauwkeurig het aantal verbruikte bytes retourneert

## Gebruiksvoorbeeld

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Construeer een RFC 5322-conform bericht
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Voer het in kleine blokken door de stroomparser
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Decodeer RFC 2047-gecodeerde woorden onafhankelijk
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP-puntverdubbeling en -deduplicatie in beide richtingen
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

## Interfacebeschrijving

- `ParserCfg`: configuratie voor de limieten van de stroomparsing, inclusief `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` en `max_snippet_byte`
- `MimeParser`: toestandsmachine voor stroomparsing, met `new`, `feed` en `finish`
- `ParsedMail`: het parseerresultaat, inclusief `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` en `attachment_li`
- `AttachmentMeta`: metadata van een bijlage, inclusief `part_idx`, `file_name`, `content_type`, `disposition`, `offset` en `len`
- `decode_rfc2047`: reguliere-expressievrije decodering van RFC 2047-gecodeerde woorden, met veilige conversie naar UTF-8, ASCII en ISO-8859-1
- `MailBuilder`: RFC 5322-berichtconstructor, met ondersteuning voor `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` en `finish`
- `DotStuffer`: SMTP-toestandsmachine voor het verdubbelen van punten, met `new`, `push` en `finish`
- `DotUnstuffer`: SMTP-toestandsmachine voor het dedupliceren van punten, met `new` en `push`, die een `DotStep` retourneert om aan te geven of het einde is bereikt en hoeveel
- `Error`: foutenum, dat `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` en `InvalidDotStream` omvat
