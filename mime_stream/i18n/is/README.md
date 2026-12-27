# mime_stream

Einumferðar streymandi RFC 5322- og MIME-greiningarforrit, skilaboðasmíðari og SMTP-stöðuvél sem er gagnsæ fyrir punkta.

Ætlað fyrir móttöku, vísun og afhendingu tölvupósts; afkóðun kóðuðra orða án reglulegra mynda, streymisgreining við hvaða bætamörk sem er, staðsetning upprunalegra afvika fylgiskjala, vernd gegn hausinnspýtingu og tvígangun og fjarlægingu punkta.

## Eiginleikar

- Einumferðar streymandi takmörkuð stöðuvél sem styður inntak í blokkum af hvaða bætamagn sem er, með úttaki sem samsvarar heildarpakka-greiningu
- Útdrættir umbúðarupplýsingar, umferðartalu og einfalt textaáfangamál; áfangamálið er örugglega skorið við UTF-8-stafamörk
- Skráir nákvæmlega byrjunar- og endamörk fylgiskjala á mörgum `multipart`-stigum í upprunalega bætastreyminu, án þess að geyma efnivið fylgiskjalanna
- Forðast stranglega of langar einstaka hauslínur, yfirgang hámarks hausa í bætum og of djúpa innfelldu byggingar
- Afkóðun RFC 2047-kóðuðra orða án reglulegra mynda, sem styður Base64, Quoted-Printable og samruna blöndu milli aðliggjandi orða
- Staðlaður RFC 5322-skilaboðasmíðari sem forðast CRLF-innspýtingu í hausheitum og hausgildum
- SMTP RFC 5321-stöðuvél fyrir tvígangun og fjarlægingu punkta án minnisúthlutunar, sem skilar nákvæmlega fjölda bætta sem hafa verið lesin

## Notkunarprófun

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Smíðaðu staðlað RFC 5322-skilaboð
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Fæðu greiningarforritinu streymisbundið í litlum blokkum
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Afkóðaðu RFC 2047-kóðuð orð aðskilið
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Tvígangun og fjarlægingu punkta í SMTP í báðar áttir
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

## Umskiptalýsing

- `ParserCfg`: Stillingar fyrir hámarki streymisgreiningar, þar á meðal `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` og `max_snippet_byte`
- `MimeParser`: Stöðuvél fyrir streymisgreiningu sem býður upp á `new`, `feed` og `finish`
- `ParsedMail`: Greiningarniðurstaða sem inniheldur `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` og `attachment_li`
- `AttachmentMeta`: Upplýsingar um fylgiskjal sem innihalda `part_idx`, `file_name`, `content_type`, `disposition`, `offset` og `len`
- `decode_rfc2047`: Afkóðun RFC 2047-kóðuðra orða án reglulegra mynda, sem styður örugga umbreytingu á milli UTF-8, ASCII og ISO-8859-1
- `MailBuilder`: RFC 5322-skilaboðasmíðari sem styður `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` og `finish`
- `DotStuffer`: SMTP-stöðuvél fyrir tvígangun punkta sem býður upp á `new`, `push` og `finish`
- `DotUnstuffer`: SMTP-stöðuvél fyrir fjarlægingu punkta sem býður upp á `new` og `push` og skilar `DotStep` sem gefur til kynna hvort lokið sé og fjölda bætta sem hafa verið lesin
- `Error`: Villulisti sem nær yfir `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` og `InvalidDotStream`
