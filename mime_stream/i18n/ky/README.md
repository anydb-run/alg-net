# mime_stream

Бир өтүүдө агымдык RFC 5322 жана MIME талдоочусу, билдирүү конструктору жана SMTP чекиттерди ачык иштетүүчү абал машинасы.

Электрондук кат кабыл алуу, индекстөө жана жеткирүү чынжырына багытталган; нөл регулярдуу туюнтма менен коддоштурулган сөздөрдү чечмелөө, каалаган байт чекитинде агымдык талдоо, тиркемелердин баштапкы офсетин аныктоо, баш сөздөргө киргизүүдөн коргоо жана чекиттерди кошуп кайталануудан арылуу ишке ашырылган.

## Өзгөчөлүктөр

- Бир өтүүдөгү агымдык чектелген абал машинасы каалаган байт бөлүктөрүн киргизүүнү колдойт, чыгарылышы толук пакетти талдоо менен бирдей
- Конверт талааларын, циклдик санагычты жана жөнөкөй тексттик кыскача мазмунду чыгарат, кыскача мазмун UTF-8 символ чекиттери боюнча коопсуз кыскартылат
- Көп деңгээлдүү `multipart` тиркемелеринин баштапкы байт агымындагы башталыш жана аяктоо аралыктарын так каттайт, тиркемелердин негизги мазмунун кэштемейт
- Өтө узун бир баш сабын, баш сөздөрдүн жалпы байт чегин жана өтө терең ич ичине жайгашууну катуу тосот
- Нөл регулярдуу туюнтма менен RFC 2047 коддоштурулган сөздөрдү чечмелөө, Base64, Quoted-Printable жана жанаша жайгашкан сөздөрдөгү боштуктарды бириктирүүнү колдойт
- Стандартка ылайык RFC 5322 билдирүү конструктору, баш аталышында жана маанисиндеги CRLF киргизүүнү тосот
- Эч эсепке алуу жасоочу эмес SMTP RFC 5321 чекиттерди кошуп кайталануудан арылтуучу абал машинасы, колдонулган байттардын санын так кайтарат

## Колдонуу мисалы

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Стандартка ылайык RFC 5322 билдирүүсүн түзүү
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Чакан бөлүктөрдү агымдык талдоочуга киргизүү
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 коддоштурулган сөздөрдү өзүнчө чечмелөө
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP чекиттерди кошуп кайталануудан арылуу айланымы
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

## Интерфейстер жөнүндө маалымат

- `ParserCfg`: агымдык талдоонун чектөөлөрүн жөндөө конфигурациясы, `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` жана `max_snippet_byte` талааларын камтыйт
- `MimeParser`: агымдык талдоо абал машинасы, `new`, `feed` жана `finish` ыкмаларын камтыйт
- `ParsedMail`: талдоо натыйжасы, `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` жана `attachment_li` талааларын камтыйт
- `AttachmentMeta`: тиркеменин метадатысы, `part_idx`, `file_name`, `content_type`, `disposition`, `offset` жана `len` талааларын камтыйт
- `decode_rfc2047`: RFC 2047 коддоштурулган сөздөрдү нөл регулярдуу туюнтма менен чечмелөө, UTF-8, ASCII жана ISO-8859-1 коддоо системаларынын коопсуз конвертациясын колдойт
- `MailBuilder`: RFC 5322 билдирүү конструктору, `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` жана `finish` мүмкүнчүлүктөрүн колдойт
- `DotStuffer`: SMTP чекиттерди кошуу абал машинасы, `new`, `push` жана `finish` ыкмаларын камтыйт
- `DotUnstuffer`: SMTP чекиттерди кайталануудан арылуу абал машинасы, `new` жана `push` ыкмаларын камтыйт, бүткөн-бүтпөгөнүн жана колдонулган байттардын санын көрсөткөн `DotStep` маанисин кайтарат
- `Error`: ката тизмеси, `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` жана `InvalidDotStream` ката түрлөрүн камтыйт
