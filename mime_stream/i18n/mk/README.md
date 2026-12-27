# mime_stream

Еднопрооден стриминг парсер за RFC 5322 и MIME, конструктор на пораки и SMTP состојбена машина со проѕирно третирање на точките.

Насочен кон приемот, индексирањето и испораката на електронска пошта; без регуларни изрази овозможува декодирање на кодирани зборови, стриминг парсирање на произволни граници на бајти, лоцирање на оригиналните поместувања на прилозите, заштита од вметнување заглавија и удвојување и отстранување дупликати на точките.

## Карактеристики

- Еднопроодна стриминг состојбена машина со ограничен број состојби што поддржува внесување во блокови од произволни бајти и дава резултат идентичен на парсирањето на целата порака.
- Извлекува полиња од ковертот, броење на циклусите и резиме во обичен текст; резимето се скратува безбедно по границите на UTF-8 знаците.
- Прецизно ги бележи почетните и крајните интервали на прилозите од повеќенивоен `multipart` во оригиналниот бајтовски тек, без да го кешира самото тело на прилозите.
- Строго ги блокира преголемите единечни заглавија, вкупниот бајтовски лимит на заглавијата и прекумерната длабочина на вгнездувањето.
- Декодирање на кодирани зборови според RFC 2047 без регуларни изрази, со поддршка за Base64, Quoted-Printable и спојување на соседни зборови преку празнини.
- Стандардизиран конструктор на пораки според RFC 5322 што ги блокира вметнувањата на CRLF во имињата и вредностите на заглавијата.
- SMTP состојбена машина според RFC 5321 за удвојување и отстранување дупликати на точки без алокација, која прецизно ја враќа бројката на потрошени бајти.

## Пример за употреба

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Конструирање стандардна порака според RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Внесување во парсерот во мали стриминг блокови
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Самостојно декодирање на кодирани зборови според RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Двојно внесување и отстранување дупликати на SMTP точки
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

## Опис на интерфејсите

- `ParserCfg`: конфигурација на лимитите за стриминг парсирање, што ги опфаќа `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` и `max_snippet_byte`.
- `MimeParser`: состојбена машина за стриминг парсирање што ги нуди `new`, `feed` и `finish`.
- `ParsedMail`: резултат од парсирањето, што ги опфаќа `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` и `attachment_li`.
- `AttachmentMeta`: метадата за прилогот, што ги опфаќа `part_idx`, `file_name`, `content_type`, `disposition`, `offset` и `len`.
- `decode_rfc2047`: декодирање на кодирани зборови според RFC 2047 без регуларни изрази, со поддршка за безбедна конверзија кон UTF-8, ASCII и ISO-8859-1.
- `MailBuilder`: конструктор на пораки според RFC 5322 што ги поддржува `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` и `finish`.
- `DotStuffer`: SMTP состојбена машина за удвојување на точки што ги нуди `new`, `push` и `finish`.
- `DotUnstuffer`: SMTP состојбена машина за отстранување дупликати на точки што ги нуди `new` и `push` и враќа `DotStep` за да покаже дали е завршено и колку бајти се потрошени.
- `Error`: еденствен тип за грешки што ги опфаќа `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` и `InvalidDotStream`.
