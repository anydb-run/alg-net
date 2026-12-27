# mime_stream

Enoprehodni tokovni parser RFC 5322 in MIME, konstruktor sporočil ter stanjski stroj za prosojnost pik v SMTP.

Namenjen verigi sprejemanja, indeksiranja in dostavljanja e-pošte; brez regularnih izrazov zagotavlja dekodiranje kodiranih besed, tokovno razčlenjevanje na poljubnih mejah bajtov, določanje izvornih premikov priponk, zaščito pred vstavljanjem glavnikov ter podvajanje in odstranjevanje pik.

## Značilnosti

- Enoprehodni tokovni končni avtomat, ki podpira dovajanje poljubnih bajtovnih blokov in izpis, ki se ujema z razčlenjevanjem celotnega paketa
- Izvleček polj ovojnice, število ciklov in povzetek v običajnem besedilu, ki se varno skrajša na mejah znakov UTF-8
- Natančno beleženje začetnih in končnih položajev priponk v večstopenjskih `multipart` sporočilih v izvornem toku bajtov, brez predpomnjenja vsebine priponk
- Strogo preprečevanje predolgih posameznih glavnikov, prekoračitve skupne omejitve bajtov glavnikov in preglobokega gnezdenja
- Dekodiranje kodiranih besed RFC 2047 brez regularnih izrazov, s podporo za Base64, Quoted-Printable in spajanje sosednjih besed z praznimi znaki
- Standardizirani konstruktor sporočil RFC 5322, ki preprečuje vstavljanje CRLF v imena in vrednosti glavnikov
- Stanjski stroj za podvajanje in odstranjevanje pik po RFC 5321 v SMTP brez alokacij, ki natančno vrne število porabljenih bajtov

## Primer uporabe

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Konstruiraj standardno sporočilo RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Tokovno dovajaj majhne bloke parserju
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Samostojno dekodiraj kodirane besede RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Dvopotežna podvojitev in odstranjevanje pik v SMTP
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

## Opis vmesnikov

- `ParserCfg`: konfiguracija omejitev tokovnega razčlenjevanja, ki vključuje `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` in `max_snippet_byte`
- `MimeParser`: stanjski stroj za tokovno razčlenjevanje, ki ponuja `new`, `feed` in `finish`
- `ParsedMail`: rezultat razčlenjevanja, ki vključuje `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` in `attachment_li`
- `AttachmentMeta`: metapodatki o priponki, ki vključujejo `part_idx`, `file_name`, `content_type`, `disposition`, `offset` in `len`
- `decode_rfc2047`: dekodiranje kodiranih besed RFC 2047 brez regularnih izrazov, ki podpira varno pretvorbo med UTF-8, ASCII in ISO-8859-1
- `MailBuilder`: graditelj sporočil po RFC 5322, podpira `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` in `finish`
- `DotStuffer`: stanski stroj za podvojenje točk v SMTP, ponuja `new`, `push`, `finish`
- `DotUnstuffer`: stanski stroj za odstranjevanje podvojenih točk v SMTP, ponuja `new`, `push`, vrne `DotStep`, ki signalizira konec in število porabljenih bajtov
- `Error`: naštevek napak, vključuje `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` in `InvalidDotStream`
