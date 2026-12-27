# mime_stream

Адзінпраходны патокавы рэзалізатор RFC 5322 і MIME, канструктар паведамленняў і празрыстая станавая машына SMTP для апрацоўкі кропак.

Для ланцужкоў прыёмлення, індэксацыі і дастаўкі паведамленняў; без рэгулярных выразкаў дэкодуе кадзіраваныя словы, патокова аналізуе даныя з любым межам байтаў, вызначае зыходныя зрушэнні ўкладанняў, абараняе ад уварвання загалоўкаў і выконвае падваенне з выдаленнем дублікатаў кропак.

## Асаблівасці

- Адзінпраходная патокавая канечная станавая машына, якая падтрымлівае падачу даных у блоках любой памеру; вынік супадае з вынікам разбору цэлага пакета.
- Выцягвае палі канверта, вылічвае колькасць цыклаў і стварае зводку ў выглядзе простага тэксту; зводка бяспечна абрываецца па межах сімвалаў UTF-8.
- Дакладна фіксуе пачатковыя і канчатковыя інтэрвалы ўкладанняў на ўзроўнях `multipart` у зыходным патоку байтаў, не кэшуючы целы ўкладанняў.
- Строга блакуе занадта доўгія асобныя загаловкі, перавышэнне агульнага аб'ёму загалоўкаў у байтах і занадта глыбокую ўкладанасць.
- Дэкадаванне кадзіраваных слоў RFC 2047 без рэгулярных выразкаў; падтрымлівае Base64, Quoted-Printable і аб'яднанне суседніх слоў праз прабелы.
- Канструктар нармальнага паведамлення RFC 5322; блакуе ўварванне CRLF у назвы і значэнні загалоўкаў.
- Без выдзялення памяці станавая машына SMTP паводле RFC 5321 для падваення і выдалення дублікатаў кропак; дакладна вяртае колькасць спажытых байтаў.

## Прыклад выкарыстання

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Стварыць нармальнае паведамленне RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Патокова падаваць у рэзалізатор невялікімі блокам
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Асобна дэкадаваць кадзіраваныя словы RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Падваенне і выдаленне дублікатаў кропак у SMTP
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

## Апісанне інтэрфейсаў

- `ParserCfg`: канфігурацыя граніц патокавага разбору, якая ўключае `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` і `max_snippet_byte`
- `MimeParser`: станавая машына патокавага разбору з метадамі `new`, `feed` і `finish`
- `ParsedMail`: вынік разбору, які ўключае `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` і `attachment_li`
- `AttachmentMeta`: метададзеныя ўкладання, якія ўключаюць `part_idx`, `file_name`, `content_type`, `disposition`, `offset` і `len`
- `decode_rfc2047`: дэкадаванне кадзіраваных слоў RFC 2047 без рэгулярных выразкаў з бяспечным пераўтварэннем у UTF-8, ASCII і ISO-8859-1
- `MailBuilder`: канструктар паведамленняў RFC 5322 з падтрымкай `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` і `finish`
- `DotStuffer`: статыстычная машына падвойнення кропак у SMTP, прапануе `new`, `push`, `finish`
- `DotUnstuffer`: статыстычная машына зняцці падвойнення кропак у SMTP, прапануе `new`, `push`, вяртае `DotStep`, які паказвае, ці завершана апрацоўка, і колькасць спажытых байтаў
- `Error`: пералік памылак, які ахоплівае `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` і `InvalidDotStream`
