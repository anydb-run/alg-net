# mime_stream

Unufoja fluiga RFC 5322- kaj MIME-analizilo, mesaĝokonstruilo kaj SMTP-staŝmaŝino pri punkta travidebleco.

Destinita al la ĉeno de retpoŝta ricevado, indeksado kaj liverado; sen regulaj esprimoj, ĝi malkodas koditajn vortojn, fluige analizas ĉe ajta bajta limo, lokalizas la originan ofseton de kromeroj, protektas kontraŭ enigo de kaponaj linioj kaj forigas duplikiĝojn per duobligado de punktoj.

## Trajtoj

- Unufoja fluiga finia staŝmaŝino, kiu akceptas enĝisĝon per blokoj de ajta bajta longo kaj produktas rezulton kongruan kun analizo de la tuta paketo
- Elprenas kovertajn kampojn, faras ciklan nombradon kaj generas purtekstan rezumon; la resumo estas sekure tranĉata ĉe UTF-8-karakteraj limoj
- Precize registras la komencajn kaj finajn intervalojn de plurnivelaj `multipart`-kromeroj en la origina bajta fluo, sen kachegi la kromeronajn enhavojn
- Strenge blokas tro longajn unuopajn kaponojn, superigon de la totala bajta limo de kaponoj kaj tro profundajn nestojn
- Sen regulaj esprimoj malkodas RFC 2047-koditajn vortojn, subtenante Base64, Quoted-Printable kaj kunfaldadon de spacoj inter apudaj vortoj
- Norma RFC 5322-mesaĝokonstruilo, kiu blokas enigon de CRLF en kaponaj nomoj kaj valoroj
- Sen alokado, SMTP-staŝmaŝino laŭ RFC 5321 por duobligado kaj forigo de duplikiĝoj de punktoj, kiu precize raportas la nombron da konsumitaj bajtoj

## Uzebla ekzemplo

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Konstruu norman RFC 5322-mesaĝon
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Fluige enĝisĝonu al la analizilo per malgrandaj blokoj
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Sendepende malkodu RFC 2047-koditajn vortojn
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Duobligu kaj forigu duplikiĝojn de punktoj en SMTP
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

## Interfaca priskribo

- `ParserCfg`: agordo de limoj por fluiga analizo, inkluzive de `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` kaj `max_snippet_byte`
- `MimeParser`: fluiga analiza staŝmaŝino, kiu provizas `new`, `feed` kaj `finish`
- `ParsedMail`: analiza rezulto, kiu enhavas `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` kaj `attachment_li`
- `AttachmentMeta`: kromera metadato, kiu enhavas `part_idx`, `file_name`, `content_type`, `disposition`, `offset` kaj `len`
- `decode_rfc2047`: senregula-ekspresa malkodilo por RFC 2047-koditaj vortoj, kiu sekure konvertas inter UTF-8, ASCII kaj ISO-8859-1
- `MailBuilder`: RFC 5322-mesaĝokonstruilo, kiu subtenas `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` kaj `finish`
- `DotStuffer`: SMTP-staŝmaŝino por duobligado de punktoj, kiu provizas `new`, `push` kaj `finish`
- `DotUnstuffer`: SMTP-staŝmaŝino por forigo de duplikiĝoj de punktoj, kiu provizas `new` kaj `push` kaj revenas `DotStep` indikantan finon kaj la nombron da konsumitaj bajtoj
- `Error`: erara enumerado, kiu ampleksas `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` kaj `InvalidDotStream`
