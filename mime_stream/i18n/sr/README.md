# mime_stream

Jednostručni strimujući parser za RFC 5322 i MIME, konstruktor poruka i SMTP automat stanja proziran za tačke.

Usmeren na lanac primanja, indeksiranja i isporuke e-pošte; bez regularnih izraza realizuje dekodiranje kodiranih reči, strimujucu analizu na proizvoljnim granicama bajtova, lociranje originalnih ofseta priloga, zaštitu od ubacivanja zaglavlja i uklanjanje duplikata udvostručavanjem tačaka.

## Karakteristike

- Jedno prolazni strimujuci konačni automat stanja; podržava unos podataka u proizvoljnim bajtovskim blokovima, izlaz je identičan analizi celog paketa
- Izvlači polja konvelopa, brojač ciklusa i rezime u običnom tekstu; rezime se bezbedno skraćuje na granicama UTF-8 znakova
- Precizno beleži početne i krajnje intervale višenivojskih `multipart` priloga u originalnom bajtovskom toku, bez keširanja tela priloga
- Strogo blokira preduge pojedinačna zaglavlja, prekoračenje ukupnog limita bajtova zaglavlja i preoduboko ugraženost
- Dekodiranje kodiranih reči RFC 2047 bez regularnih izraza, sa podrškom za Base64, Quoted-Printable i sklapanje susednih reči prazninom
- Normiran konstruktor poruka RFC 5322, blokira CRLF ubacivanje u imenima i vrednostima zaglavlja
- SMTP RFC 5321 automat za udvostručavanje i uklanjanje duplikata tačaka bez alokacije; precizno vraća broj potrošenih bajtova

## Primer korišćenja

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Konstruiši normiranu poruku RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Strimuj ulaz parseru u malim blokovima
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Neovisno dekodiraj kodirane reči RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP udvostručavanje i uklanjanje duplikata tačaka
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

## Opis interfejsa

- `ParserCfg`: konfiguracija limita za strimujucu analizu, uključuje `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` i `max_snippet_byte`
- `MimeParser`: strimujuci automat stanja za analizu, pruža `new`, `feed`, `finish`
- `ParsedMail`: rezultat analize, uključuje `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` i `attachment_li`
- `AttachmentMeta`: metapodaci o prilogu, uključuje `part_idx`, `file_name`, `content_type`, `disposition`, `offset` i `len`
- `decode_rfc2047`: dekodiranje kodiranih reči RFC 2047 bez regularnih izraza, sa bezbednom konverzijom u UTF-8, ASCII i ISO-8859-1
- `MailBuilder`: konstruktor poruka RFC 5322, podržava `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` i `finish`
- `DotStuffer`: SMTP automat za udvostručavanje tačaka, pruža `new`, `push`, `finish`
- `DotUnstuffer`: SMTP automat za uklanjanje duplikata tačaka, pruža `new`, `push`; vraća `DotStep` koji ukazuje da li je postupak završen i broj potrošenih bajtova
- `Error`: enumeracija grešaka koja obuhvata `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` i `InvalidDotStream`
