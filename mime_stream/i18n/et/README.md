# mime_stream

Ühe läbimänguga voog-RFC 5322- ja MIME-parsija, sõnumikonstruktor ning SMTP punktide läbipaistev olekumasin.

E-posti vastuvõtmise, indekseerimise ja edastamise ahelale suunatud; nullregulaaravaldenditega kodeeritud sõnade dekodeerimine, suvaliste baitide piiridel toimiv voogparsimine, manuste algupäraste niheasendite määramine, päiste sisestamise kaitse ja punktide topeltmiskirjutuse eemaldamine.

## Omadused

- Ühe läbimänguga voog-piiratud olekumasin, mis toetab suvaliste baitidega tükeldatud andmete sisestamist; väljund on sama, mis tervikliku pakendi parsimisel
- Konverentiväljade, tsüklilise arvestuse ja puhttekstilise kokkuvõtte eraldamine; kokkuvõte kärbitakse ohutult UTF-8 märgipiiridel
- Mitmetasemeliste `multipart`-manuste algus- ja lõppasemed algupärases baitivoos registreeritakse täpselt, manuste sisu ei hoia mällu
- Tugevalt blokeeritakse liiga pikad üksikpäised, päiste kogupikkuse ülempiirid ja liiga sügav pesastumine
- Nullregulaaravaldenditega RFC 2047 kodeeritud sõnade dekodeerimine, toetab Base64-d, Quoted-Printable'i ja naabersõnade tühikute kokkulükkamist
- Standardile vastav RFC 5322 sõnumikonstruktor, mis blokeerib päisenimetuses ja päiseväärtuses esineva CRLF-i sisestamise
- Alokatsioonideta SMTP RFC 5321 punktide topeltmiskirjutuse ja eemaldamise olekumasin, mis tagastab täpselt tarbitud baitide arvu

## Kasutusnäide

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Konstrueeri standardile vastav RFC 5322 sõnum
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Sööda parsijale vooguna väikeste tükkidena
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Dekodeeri RFC 2047 kodeeritud sõnad eraldi
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP punktide topeltmiskirjutus ja eemaldamine edasi-tagasi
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

## Liidesed

- `ParserCfg`: voogparsimise piirangute konfiguratsioon, sisaldab `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` ja `max_snippet_byte`
- `MimeParser`: voogparsimise olekumasin, pakub `new`, `feed` ja `finish`
- `ParsedMail`: parsimistulemus, sisaldab `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` ja `attachment_li`
- `AttachmentMeta`: manuse metaandmed, sisaldavad `part_idx`, `file_name`, `content_type`, `disposition`, `offset` ja `len`
- `decode_rfc2047`: nullregulaaravaldenditega RFC 2047 kodeeritud sõnade dekodeerimine, toetab ohutut teisendamist UTF-8, ASCII ja ISO-8859-1 vahel
- `MailBuilder`: RFC 5322 sõnumikonstruktor, toetab `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` ja `finish`
- `DotStuffer`: SMTP punktide topeltmiskirjutuse olekumasin, pakub `new`, `push` ja `finish`
- `DotUnstuffer`: SMTP punktide eemaldamise olekumasin, pakub `new` ja `push`, tagastab `DotStep`, mis näitab lõppemist ja tarbitud baitide arvu
- `Error`: veaenum, hõlmab `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` ja `InvalidDotStream`
