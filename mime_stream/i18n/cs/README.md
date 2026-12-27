# mime_stream

Jednoprochodový streamovací parser RFC 5322 a MIME, konstruktér zpráv a transparentní stavový automat pro tečky v SMTP.

Určeno pro příjem, indexaci a doručování e-mailů: dekódování kódovaných slov bez regulárních výrazů, streamovací analýza na libovolných hranicích bajtů, lokalizace původních posunů příloh, ochrana proti vkládání hlaviček a odstraňování duplicit zdvojených teček.

## Vlastnosti

- Jednoprochodový streamovací konečný automat s možností vkládání libovolných bajtových bloků; výstup odpovídá analýze celé zprávy
- Extrakce polí obálky, počítání cyklů a souhrnu v prostém textu; souhrn je bezpečně oříznut na hranicích znaků UTF-8
- Přesné zaznamenání počátečních a koncových intervalů příloh na více úrovních `multipart` v původním toku bajtů bez ukládání obsahu příloh do mezipaměti
- Přísné blokování nadměrně dlouhých jednotlivých hlaviček, překročení celkového limitu bajtů hlaviček a příliš hluboké vnořenosti
- Dekódování kódovaných slov RFC 2047 bez regulárních výrazů s podporou Base64, Quoted-Printable a skládání sousedních slov s mezerami
- Standardní konstruktér zpráv RFC 5322 s blokováním vkládání CRLF do názvů i hodnot hlaviček
- Stavový automat SMTP RFC 5321 pro zdvojení a odstraňování duplicitních teček bez alokace; přesně vrací počet spotřebovaných bajtů

## Ukázka použití

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Sestavte standardní zprávu RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Postupně streamujte data do parseru v malých blocích
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Samostatně dekódujte kódovaná slova RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Obousměrné zdvojení a odstraňování duplicitních teček v SMTP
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

## Popis rozhraní

- `ParserCfg`: konfigurace limitů streamovací analýzy obsahující `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` a `max_snippet_byte`
- `MimeParser`: stavový automat pro streamovací analýzu poskytující `new`, `feed` a `finish`
- `ParsedMail`: výsledek analýzy obsahující `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` a `attachment_li`
- `AttachmentMeta`: metadata přílohy obsahující `part_idx`, `file_name`, `content_type`, `disposition`, `offset` a `len`
- `decode_rfc2047`: dekódování kódovaných slov RFC 2047 bez regulárních výrazů s bezpečnou konverzí UTF-8, ASCII a ISO-8859-1
- `MailBuilder`: konstruktér zpráv RFC 5322 s podporou `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` a `finish`
- `DotStuffer`: stavový automat pro zdvojení teček v SMTP poskytující `new`, `push` a `finish`
- `DotUnstuffer`: stavový automat pro odstraňování duplicitních teček v SMTP poskytující `new` a `push`, vrací `DotStep` označující konec a počet spotřebovaných bajtů
- `Error`: výčet chyb zahrnující `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` a `InvalidDotStream`
