# mime_stream

Analitzador de flux d'una sola passada per a RFC 5322 i MIME, constructor de missatges i màquina d'estats transparent als punts per a SMTP.

Orientat a la cadena de recepció, indexació i lliurament de correu, amb decodificació de paraules codificades sense cap expressió regular, anàlisi en flux a qualsevol límit de bytes, localització de desplaçaments originals d'adjunts, protecció contra la injecció de capçaleres i eliminació de duplicats de punts.

## Característiques

- Màquina d'estats finita de flux d'una sola passada, que admet l'alimentació en blocs de qualsevol mida de bytes i produeix un resultat coherent amb l'anàlisi del paquet complet
- Extreu els camps de l'envelopa, el comptatge de rebots i un resum en text pla, amb truncament segur als límits de caràcters UTF-8
- Registra amb precisió els intervals d'inici i final de cada fitxer adjunt `multipart` anidot a nivells múltiples dins del flux de bytes original, sense emmagatzemar el contingut dels adjunts
- Bloqueja estrictament les capçaleres individuals excessivament llargues, el límit total de bytes de capçalera i els anidaments excessivament profunds
- Decodificació de paraules codificades RFC 2047 sense cap expressió regular, compatible amb Base64, Quoted-Printable i el plegat d'espais entre paraules adjacents
- Constructor de missatges RFC 5322 normalitzat que bloqueja la injecció de CRLF als noms i valors de les capçaleres
- Màquina d'estats per a la duplicació i eliminació de punts segons SMTP RFC 5321, sense assignacions, que retorna amb precisió el nombre de bytes consumits

## Exemple d'ús

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Construeix un missatge RFC 5322 normalitzat
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Alimenteu l'analitzador en flux mitjançant blocs petits
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Descodifiqueu de manera independent les paraules codificades RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Anada i tornada de duplicació i eliminació de punts de SMTP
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

## Documentació de les interfícies

- `ParserCfg`: configuració dels límits d'anàlisi en flux, que inclou `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` i `max_snippet_byte`
- `MimeParser`: màquina d'estats per a l'anàlisi en flux, que ofereix `new`, `feed` i `finish`
- `ParsedMail`: resultat de l'anàlisi, que inclou `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` i `attachment_li`
- `AttachmentMeta`: metadades d'un fitxer adjunt, que inclou `part_idx`, `file_name`, `content_type`, `disposition`, `offset` i `len`
- `decode_rfc2047`: decodificació de paraules codificades RFC 2047 sense cap expressió regular, amb conversions segures entre UTF-8, ASCII i ISO-8859-1
- `MailBuilder`: constructor de missatges RFC 5322, compatible amb `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` i `finish`
- `DotStuffer`: màquina d'estats per a la duplicació de punts en SMTP, que ofereix `new`, `push` i `finish`
- `DotUnstuffer`: màquina d'estats per a l'eliminació de duplicats de punts en SMTP, que ofereix `new` i `push` i retorna un `DotStep` que indica si s'ha finalitzat i el nombre de bytes consumits
- `Error`: enumeració d'errors que abasta `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` i `InvalidDotStream`
