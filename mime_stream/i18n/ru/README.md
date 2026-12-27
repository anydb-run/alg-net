# mime_stream

Однократный потоковый парсер RFC 5322 и MIME, конструктор сообщений и прозрачная конечная машина удвоения точек для SMTP.

Для цепочки приёма, индексирования и доставки писем: декодирование закодированных слов без регулярных выражений, потоковый разбор по произвольным байтовым границам, определение исходных смещений вложений, защита от инъекции заголовков и устранение дублирования точек.

## Особенности

- Однократная потоковая конечная машина, поддерживающая подачу данных произвольными байтовыми блоками; результат идентичен разбору целого пакета
- Извлечение полей конверта, счётчика и текстовой сводки; сводка безопасно усекается по границам символов UTF-8
- Точное фиксирование начальных и конечных смещений вложений на всех уровнях `multipart` в исходном байтовом потоке без кэширования содержимого вложений
- Строгая блокировка сверхдлинных отдельных заголовков, превышения общего лимита байтов заголовков и чрезмерной вложенности
- Декодирование закодированных слов RFC 2047 без регулярных выражений с поддержкой Base64, Quoted-Printable и сокращения пробелов между соседними словами
- Конструктор сообщений RFC 5322 в соответствии со стандартом, блокирующий инъекции CRLF в имена и значения заголовков
- Неаллокационная конечная машина удвоения и устранения дублирования точек для SMTP RFC 5321, точно возвращающая число потреблённых байтов

## Пример использования

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Создание стандартизированного сообщения RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Подача данных в парсер потоком небольших блоков
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Независимое декодирование закодированных слов RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Двустороннее удвоение и устранение дублирования точек в SMTP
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

## Описание интерфейсов

- `ParserCfg`: конфигурация лимитов потокового разбора, включающая `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` и `max_snippet_byte`
- `MimeParser`: конечная машина потокового разбора, предоставляющая методы `new`, `feed` и `finish`
- `ParsedMail`: результат разбора, включающий `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` и `attachment_li`
- `AttachmentMeta`: метаданные вложения, включающие `part_idx`, `file_name`, `content_type`, `disposition`, `offset` и `len`
- `decode_rfc2047`: декодирование закодированных слов RFC 2047 без регулярных выражений с безопасным преобразованием между UTF-8, ASCII и ISO-8859-1
- `MailBuilder`: конструктор сообщений RFC 5322, поддерживающий `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` и `finish`
- `DotStuffer`: конечная машина удвоения точек в SMTP, предоставляющая методы `new`, `push` и `finish`
- `DotUnstuffer`: конечная машина устранения дублирования точек в SMTP, предоставляющая методы `new` и `push` и возвращающая `DotStep` с указанием завершения и числа потреблённых байтов
- `Error`: перечисление ошибок, охватывающее `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` и `InvalidDotStream`
