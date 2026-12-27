# mime_stream

Egynyes, folyamatos RFC 5322- és MIME-elemző, üzenetkonstruáló és SMTP-pontok transzparens állapotgépe.

E-mailfogadási, -indexelési és -beszállítási láncokhoz: reguláris kifejezés nélkül a kódolt szavak dekódolása, tetszőleges bájthatáron való folyamatos elemzés, a mellékletek eredeti eltolásának meghatározása, a fejlécbecsempészés elleni védelem és a pontok duplázásán alapuló deduplikáció.

## Jellemzők

- Egynyes, folyamatos véges állapotgép, amely tetszőleges bájtos blokkok betáplálását támogatja, és azonos kimenetet ad, mint a teljes csomag elemzése
- Borítékmezők kinyerése, ciklusszámítás és tiszta szöveges kivonat, amely UTF-8 karakterhatárok mentén biztonságosan csonkít
- Pontosan rögzíti a többszintű `multipart` mellékletek kezdő- és végpozícióját az eredeti bájtfolyamban, anélkül, hogy a melléklet törzsét gyorsítótárazná
- Szigorúan blokkolja a túl hosszú egyedi fejléceket, a fejlécek összesített bájthatárát és a túl mély ágyazást
- Reguláris kifejezés nélküli RFC 2047-kódolt szavak dekódolása, Base64, Quoted-Printable és a szomszédos szavak közti üres karakterek összefűzésének támogatásával
- RFC 5322-kompatibilis üzenetkonstruáló, amely blokkolja a fejlécnevekbe és értékekbe történő CRLF-becsempészést
- Nincs allokációt igénylő SMTP RFC 5321-pontok duplázására és deduplikálására szolgáló állapotgép, amely pontosan visszaadja a feldolgozott bájtok számát

## Használati példa

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // RFC 5322-kompatibilis üzenet létrehozása
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Kis blokkokban, folyamatosan betáplálni az elemzőhöz
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047-kódolt szavak önálló dekódolása
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP-pontok duplázása és deduplikálása oda-vissza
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

## Felületi ismertető

- `ParserCfg`: Folyamatos elemzési korlátok konfigurációja, amely a `max_header_line_byte`, a `max_header_total_byte`, a `max_nest_depth` és a `max_snippet_byte` értékeket tartalmazza
- `MimeParser`: Folyamatos elemzésre szolgáló állapotgép, amely a `new`, a `feed` és a `finish` műveleteket biztosítja
- `ParsedMail`: Az elemzés eredménye, amely a `from`, a `to_li`, a `cc_li`, a `subject`, a `date`, a `message_id`, az `in_reply_to`, az `auto_submitted`, a `received_cnt`, a `snippet` és az `attachment_li` mezőket tartalmazza
- `AttachmentMeta`: Mellékletmetadatok, amelyek a `part_idx`, a `file_name`, a `content_type`, a `disposition`, az `offset` és a `len` mezőket tartalmazzák
- `decode_rfc2047`: Reguláris kifejezés nélküli dekódoló RFC 2047-kódolt szavakhoz, amely biztonságos konverziót támogat UTF-8, ASCII és ISO-8859-1 között
- `MailBuilder`: RFC 5322-üzenetkonstruáló, amely a `from`, a `to`, a `cc`, a `subject`, a `date`, a `message_id`, a `reply_to`, a `references`, a `received`, a `header`, a `body_text` és a `finish` műveleteket támogatja
- `DotStuffer`: SMTP pontduplázó állapotgép, `new`, `push`, `finish` metódusokkal
- `DotUnstuffer`: SMTP pontdeduplikáló állapotgép, `new`, `push` metódusokkal, `DotStep` értéket ad vissza, amely jelzi, hogy befejeződött-e, valamint a feldolgozott bájtok számát
- `Error`: hibaenum, amely lefedi a következőket: `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` és `InvalidDotStream`
