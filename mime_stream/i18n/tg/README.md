# mime_stream

Таҳлилгари якмавридаи ҷараёнии RFC 5322 ва MIME, сохтагари паёмҳо ва автомати ҳолатии нуқтагузории шаффофи SMTP.

Барои занҷири қабул, индекссозӣ ва расонидани почта пешбинӣ шудааст: бе истифода аз ифодаҳои муқаррарӣ декод кардани калимаҳои рамзгузоришуда, таҳлили ҷараёнии ҳар гуна сарҳади байтӣ, муайян кардани офсати аслии иловаҳо, муҳофизат аз воридсозии сарлавҳаҳо ва хатто кардани нуқтаҳои такрорӣ.

## Хусусиятҳо

- Автомати ҳолатии маҳдуди якмавридаи ҷараёнӣ, ки ғизо додани блокҳои ҳар гуна байтиро дастгирӣ мекунад ва баромади он бо таҳлили бастаи пурра яксон аст
- Баровардани майдонҳои конверт, шумориши даврҳо ва хулосаи матни сода; хулоса мутобиқи сарҳади аломатҳои UTF-8 бехатар бурида мешавад
- Дақиқ сабт кардани фосилаҳои оғоз ва анҷоми иловаҳои бисёрсатҳаи `multipart` дар ҷараёни аслии байтӣ, бе нигоҳ доштани матни иловаҳо дар кэш
- Ҷилавгирии қатъии сарлавҳаҳои алоҳидаи аз ҳад тӯлонӣ, ҳадди ниҳоии байтҳои ҳамаи сарлавҳаҳо ва қабатбандии аз ҳад амиқ
- Декод кардани калимаҳои рамзгузоришудаи RFC 2047 бе истифода аз ифодаҳои муқаррарӣ, бо дастгирии Base64, Quoted-Printable ва муттаҳид кардани калимаҳои паҳлу бо фосила
- Сохтагари стандартии паёмҳои RFC 5322, ки воридсозии CRLF-ро дар ном ва қимати сарлавҳаҳо пешгирӣ мекунад
- Автомати ҳолатии бе ҷудокунии захира барои дучанд кардан ва хатто кардани нуқтаҳо дар SMTP RFC 5321, ки дақиқ шумораи байтҳои истеъмолшударо бармегардонад

## Намоиши истифода

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Сохтани паёми стандартии RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Ғизо додани таҳлилгар ба таври ҷараёнӣ бо блокҳои хурд
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Декод кардани мустақилонаи калимаҳои рамзгузоришудаи RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Дучанд кардан ва хатто кардани нуқтаҳо дар SMTP ва баргардондан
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

## Шарҳи интерфейсҳо

- `ParserCfg`: танзимоти ҳадди болои таҳлили ҷараёнӣ, ки `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` ва `max_snippet_byte`-ро дар бар мегирад
- `MimeParser`：машинаи ҳолатии таҳлили ҷараёнӣ, ки `new`, `feed`, `finish`-ро пешниҳод мекунад
- `ParsedMail`：натиҷаи таҳлил, ки `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` ва `attachment_li`-ро дар бар мегирад
- `AttachmentMeta`：метамаълумоти илова, ки `part_idx`, `file_name`, `content_type`, `disposition`, `offset` ва `len`-ро дар бар мегирад
- `decode_rfc2047`：декодкунии бидуни ифодаҳои муқаррарӣ барои калимаҳои рамзгузоришудаи RFC 2047, бо дастгирии табдили бехатари UTF-8, ASCII ва ISO-8859-1
- `MailBuilder`：созандаи паёми RFC 5322, ки `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` ва `finish`-ро дастгирӣ мекунад
- `DotStuffer`：машинаи ҳолатии дучанд кардани нуқтаҳо дар SMTP, ки `new`, `push`, `finish`-ро пешниҳод мекунад
- `DotUnstuffer`：машинаи ҳолатии хориҷ кардани такрори нуқтаҳо дар SMTP, ки `new`, `push`-ро пешниҳод карда, `DotStep`-ро барои нишон додани анҷом ёфтани раванд ва шумораи байтҳои истеъмолшуда бармегардонад
- `Error`：энумератори хатоҳо, ки `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` ва `InvalidDotStream`-ро дар бар мегирад
