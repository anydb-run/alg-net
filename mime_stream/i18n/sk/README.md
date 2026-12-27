# mime_stream

Jednoprechodový streamovací parser RFC 5322 a MIME, konštruktor správ a stavový automat SMTP transparentný voči bodkám.

Určený pre príjem, indexovanie a doručovanie e-mailov; bez regulárnych výrazov implementuje dekódovanie kódovaných slov, streamovací parsing pri ľubovoľných hraniciach bajtov, lokalizáciu pôvodných posunov príloh, ochranu pred vstrekovaním hlavičiek a odstraňovanie duplikátov zdvojením bodiek.

## Funkcie

- Jednoprechodový streamovací konečný automat s podporou vkladania v ľubovoľných bajtových blokoch; výstup zodpovedá výsledku parsingu celého balíka
- Extrahuje polia obálky, počet cyklov a textové zhrnutie; zhrnutie sa bezpečne oreže na hraniciach znakov UTF-8
- Presne zaznamenáva začiatočné a koncové intervaly príloh na viacerých úrovniach `multipart` v pôvodnom bajtovom toku bez ukládania obsahu príloh do vyrovnávacej pamäte
- Prísne blokuje nadmerne dlhú jednotlivú hlavičku, prekročenie celkového limitu bajtov hlavičiek a príliš hlboké vnorenie
- Dekódovanie kódovaných slov RFC 2047 bez regulárnych výrazov; podporuje Base64, Quoted-Printable a zlučovanie susedných slov s medzerami
- Štandardizovaný konštruktor správ RFC 5322, ktorý blokuje vstrekovanie CRLF do názvov aj hodnôt hlavičiek
- S Stavový automat SMTP pre RFC 5321 bez alokácie pamäte pre zdvojenie a odstraňovanie duplikátov bodiek; presne vráta počet spracovaných bajtov

## Ukážka použitia

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Konštruujte štandardnú správu RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Postupne dodávajte parseru v malých blokoch
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Samostatne dekódujte kódované slová RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Round-trip zdvoja a odstraňovania duplikátov bodiek v SMTP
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

## Popis rozhrania

- `ParserCfg`: Konfigurácia limitov streamovacieho parsingu vrátane `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` a `max_snippet_byte`
- `MimeParser`: Streamovací stavový automat; poskytuje metódy `new`, `feed` a `finish`
- `ParsedMail`: Výsledok parsingu vrátane `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` a `attachment_li`
- `AttachmentMeta`: Metadáta prílohy vrátane `part_idx`, `file_name`, `content_type`, `disposition`, `offset` a `len`
- `decode_rfc2047`: Dekódovanie kódovaných slov RFC 2047 bez regulárnych výrazov; bezpečná konverzia medzi UTF-8, ASCII a ISO-8859-1
- `MailBuilder`: Konštruktor správ RFC 5322; podporuje `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` a `finish`
- `DotStuffer`: Stavový automat pre zdvojovanie bodiek v SMTP; poskytuje metódy `new`, `push` a `finish`
- `DotUnstuffer`: Stavový automat pre odstraňovanie duplikátov bodiek v SMTP; poskytuje metódy `new` a `push` a vráta `DotStep` s indikáciou konca a počtom spracovaných bajtov
- `Error`: Výčet chýb zahŕňajúci `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` a `InvalidDotStream`
