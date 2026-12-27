# mime_stream

Однопрохідний потоковий парсер RFC 5322 і MIME, конструктор повідомлень та станова машина SMTP із прозорим обробленням крапок.

Призначений для приймання, індексації та доставки електронних листів: без регулярних виразів розкодовує кодовані слова, потоково аналізує дані з довільними межами байтів, визначає початкові зміщення вложений, захищає від вставки заголовків і видаляє дублікати подвоєних крапок.

## Можливості

- Однопрохідна потокова машина з кінцевою кількістю станів, що підтримує подачу даних довільними байтовими блоками та видає результат, еквівалентний розбору цілого пакета
- Витягує поля конверта, обчислює кількості та створює стислий виклад у вигляді тексту; виклад безпечно обрізається за межами символів UTF-8
- Точно фіксує початкові й кінцеві діапазони багаторівневих вложений `multipart` у вихідному потоці байтів, не кешуючи тіла вложений
- Суворо блокує надто довгі окремі заголовки, перевищення загальної байтової межі заголовків і надмірно глибоке вкладення
- Без регулярних виразів розкодовує кодовані слова за RFC 2047, підтримуючи Base64, Quoted-Printable та об'єднання сусідніх слів із прогалинами
- Стандартизований конструктор повідомлень RFC 5322, що блокує вставку CRLF у назви й значення заголовків
- Без виділення пам'яті станова машина для подвоєння й усунення дублікатів крапок за SMTP RFC 5321, яка точно повертає кількість спожитих байтів

## Приклад використання

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Створити стандартне повідомлення RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Потоково подавати до парсера невеликими блоками
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Незалежно розкодувати кодовані слова RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Подвоїти й усунути дублікати крапок у SMTP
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

## Опис інтерфейсів

- `ParserCfg`: конфігурація обмежень потокового розбору, що містить `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` і `max_snippet_byte`
- `MimeParser`: станова машина потокового розбору, що надає методи `new`, `feed` і `finish`
- `ParsedMail`: результат розбору, що містить `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` і `attachment_li`
- `AttachmentMeta`: метадані вкладки, що містять `part_idx`, `file_name`, `content_type`, `disposition`, `offset` і `len`
- `decode_rfc2047`: без регулярних виразів розкодовує кодовані слова RFC 2047, безпечно конвертуючи їх у UTF-8, ASCII та ISO-8859-1
- `MailBuilder`: конструктор повідомлень RFC 5322, що підтримує `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` і `finish`
- `DotStuffer`: станова машина для подвоєння крапок у SMTP, що надає методи `new`, `push` і `finish`
- `DotUnstuffer`: скінченний автомат для видалення зайвих крапок у потоці SMTP, надає `new` та `push`, повертає `DotStep`, який вказує, чи завершено обробку, та кількість спожитих байтів
- `Error`: перелік помилок, що охоплює `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` та `InvalidDotStream`
