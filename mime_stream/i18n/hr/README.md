# mime_stream

Jednoprolazni strujni RFC 5322 i MIME parser, konstruktor poruka te SMTP stroj s transparentnom obradom točaka.

Namijenjen lancu prijema, indeksiranja i isporuke e-pošte, bez regularnih izraza provodi dekodiranje kodiranih riječi, strujno parsiranje na granicama proizvoljnih bajtova, lociranje izvornih pomaka privitaka, zaštitu od ubrizgavanja zaglavlja i uklanjanje duplikata udvostručavanjem točaka.

## Značajke

- Jednoprolazni strujni stroj s konačnim stanjima koji podržava unos podataka u blokovima proizvoljne duljine, a izlaz je identičan parsiranju cijele poruke
- Izdvaja polja omotnice, broji cikluse i generira sažetak u čistom tekstu, koji se sigurno skraćuje na granicama UTF-8 znakova
- Precizno bilježi početne i završne raspone višestrukih privitaka `multipart` u izvornom bajtovnom toku, bez predmemoriranja tijela privitaka
- Strogo blokira preduga pojedinačna zaglavlja, ukupni broj bajtova zaglavlja i previsoku dubinu ugniježđenosti
- Dekodira kodirane riječi iz RFC 2047 bez regularnih izraza, uz podršku za Base64, Quoted-Printable i spajanje susjednih riječi razmacima
- Standardizirani konstruktor poruka RFC 5322 koji blokira ubrizgavanje CRLF-a u nazive i vrijednosti zaglavlja
- SMTP stroj za udvostručavanje i uklanjanje duplikata točaka prema RFC 5321 bez alokacije memorije, koji precizno vraća broj potrošenih bajtova

## Primjer upotrebe

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Konstruirajte standardnu poruku RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Postupno unosite podatke u parser u malim blokovima
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Samostalno dekodirajte kodirane riječi RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Odrađujte udvostručavanje i uklanjanje duplikata točaka u SMTP-u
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

## Opis sučelja

- `ParserCfg`：konfiguracija ograničenja strujnog parsiranja, koja uključuje `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` i `max_snippet_byte`
- `MimeParser`：strujni stroj za parsiranje koji pruža metode `new`, `feed` i `finish`
- `ParsedMail`：rezultat parsiranja koji uključuje `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` i `attachment_li`
- `AttachmentMeta`：metapodaci o privitku koji uključuju `part_idx`, `file_name`, `content_type`, `disposition`, `offset` i `len`
- `decode_rfc2047`：dekodira kodirane riječi RFC 2047 bez regularnih izraza, uz sigurnu konverziju na UTF-8, ASCII i ISO-8859-1
- `MailBuilder`：konstruktor poruka RFC 5322 koji podržava `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` i `finish`
- `DotStuffer`：SMTP stroj za udvostručavanje točaka koji pruža metode `new`, `push` i `finish`
- `DotUnstuffer`：SMTP stroj stanja za uklanjanje duplikata točaka, pruža `new`, `push`, a vraća `DotStep` koji označava je li dovršeno i broj potrošenih bajtova
- `Error`：enumeracija pogrešaka, obuhvaća `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` i `InvalidDotStream`
