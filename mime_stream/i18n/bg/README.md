# mime_stream

Еднопроходен потоков RFC 5322 и MIME парсер, конструктор на съобщения и SMTP машина със състояния, прозрачна към точките.

Насочен към веригата за приемане, индексиране и доставка на имейли; без регулярни изрази осъществява декодиране на кодирани думи, потоково разглеждане при произволни байтови граници, локализиране на оригиналните офсети на прикачените файлове, защита срещу вмъкване на заглавия и премахване на дублирани точки чрез удвояване.

## Характеристики

- Еднопроходна потокова машина с крайни състояния, поддържаща подаване на произволни байтови блокове, с резултат, съвместим с разглеждането на целия пакет
- Извлича полетата на плика, броя на циклите и краткия текст, като фрагментът се отсича безопасно по границите на UTF-8 символите
- Прецизно записва началните и крайните интервали на прикачените файлове от много нива `multipart` в оригиналния байтов поток, без да кешира съдържанието на прикачените файлове
- Строго блокира прекалено дълги отделни заглавия, превишаване на общия байтов лимит на заглавията и прекомерна дълбочина на вложеността
- Декодиране на кодирани думи по RFC 2047 без регулярни изрази, с поддръжка на Base64, Quoted-Printable и сливане на интервали между съседни думи
- Стандартизиран конструктор на RFC 5322 съобщения, блокиращ вмъкването на CRLF в имената и стойностите на заглавията
- SMTP RFC 5321 машина със състояния за удвояване на точки и премахване на дублирани точки без аллокации, която прецизно връща броя на потребените байтове

## Пример за употреба

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Конструирайте валидно RFC 5322 съобщение
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Подавайте го потоково на парсера на малки блокове
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Декодирайте самостоятелно кодирани думи по RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Двупосочно удвояване и премахване на дублирани точки в SMTP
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

## Описание на интерфейсите

- `ParserCfg`: конфигурация на лимитите за потоково разглеждане, включваща `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` и `max_snippet_byte`
- `MimeParser`: потокова машина със състояния за разглеждане, предоставяща `new`, `feed` и `finish`
- `ParsedMail`: резултат от разглеждането, включващ `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` и `attachment_li`
- `AttachmentMeta`: метаданни за прикачен файл, включващи `part_idx`, `file_name`, `content_type`, `disposition`, `offset` и `len`
- `decode_rfc2047`: декодира кодираните думи по RFC 2047 без регулярни изрази, с поддръжка за безопасно преобразуване между UTF-8, ASCII и ISO-8859-1
- `MailBuilder`: конструктор на RFC 5322 съобщения, поддържащ `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` и `finish`
- `DotStuffer`: SMTP машина със състояния за удвояване на точки, предоставяща `new`, `push` и `finish`
- `DotUnstuffer`: SMTP машина със състояния за премахване на дублирани точки, предоставяща `new` и `push`, връщаща `DotStep`, който показва дали обработката е завършена и броя на потребените байтове
- `Error`: перечисление на грешки, обхващащо `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` и `InvalidDotStream`
