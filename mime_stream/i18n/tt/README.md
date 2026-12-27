# mime_stream

Бер үтешле агымлы RFC 5322 һәм MIME парсеры, хәбәр конструкторы һәм SMTP нокталарын нәзәрәтсез рәвештә эшкәртү халәт машинасы.

Хат кабул итү, индексләү һәм җиткерү чылбыры өчен; нуль регуляр экспрессия белән кодланган сүзләрне декодлау, теләсә нинди байт чигендә агымлы парсерлау, кушымталарның башлангыч байт тайпылышын билгеләү, башлыкка код инъекциясеннән саклау һәм нокталарны икеләтеп кабатлануларын бетерү.

## Мөмкинлекләр

- Бер үтешле агымлы чикле халәт машинасы, теләсә нинди байт күләмендәге өлешләрне агымлы рәвештә кертергә мөмкинлек бирә, чыгарылышы тулы пакетны парсерлау нәтиҗәсе белән бер үк
- Конверт кырларын, цикл санагын һәм ябай текст йомгагын чыгара; йомгак UTF-8 символ чикләре буенча имин рәвештә киселә
- Күп дәрәҗәле `multipart` кушымталарының башлангыч байт агымындагы башлангыч һәм ахыргы диапазоннарын төгәл теркәй, кушымта тәнен кэшлаган юк
- Озынлыгы чиктән ашкан аерым башлыкларны, башлыкларның гомуми байт чиген һәм тирән эчтәшлек дәрәҗәсен катгый туктата
- Нуль регуляр экспрессия белән RFC 2047 кодланган сүзләрен декодлый, Base64, Quoted-Printable һәм янәшә сүзләр арасындагы бушлыкларны берләштерүне хуплый
- RFC 5322 хәбәре конструкторын стандартка туры китерә, башлык исемнәре һәм кыйммәтләрендәге CRLF инъекцияләрен туктата
- Нуль бүленешле SMTP RFC 5321 нокта икеләтү һәм кабатлардан чистарту халәт машинасы, кулланылган байтлар санын төгәл кайтара

## Куллану мисалы

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // RFC 5322 стандартына туры килгән хат төзибез
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Парсерга өлешләп агым рәвешендә кертәбез
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 кодланган сүзләрен аерым декодлыйбыз
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP нокта икеләтү һәм кабатлардан чистарту туры-кайтуы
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

## Интерфейс аңлатмасы

- `ParserCfg`: агымлы анализ өчен чикләү конфигурациясе, `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` һәм `max_snippet_byte` үз эченә ала
- `MimeParser`: агымлы анализ халәт машинасы, `new`, `feed`, `finish` тәкъдим итә
- `ParsedMail`: анализ нәтиҗәсе, `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` һәм `attachment_li` үз эченә ала
- `AttachmentMeta`: кушымта метамәгълүматы, `part_idx`, `file_name`, `content_type`, `disposition`, `offset` һәм `len` үз эченә ала
- `decode_rfc2047`: регуляр экспрессияләр кулланмыйча RFC 2047 кодланган сүзләрен декодлый, UTF-8, ASCII һәм ISO-8859-1 имин әверелдерүен хуплый
- `MailBuilder`: RFC 5322 хат төзүче, `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` һәм `finish` хуплый
- `DotStuffer`: SMTP нокта икеләтү халәт машинасы, `new`, `push`, `finish` тәкъдим итә
- `DotUnstuffer`: SMTP нокта кабатлардан чистарту халәт машинасы, `new`, `push` тәкъдим итә, `DotStep` кайтара — тәмамланмавын һәм кулланылган байтлар санын күрсәтә
- `Error`: хата исемлеге, `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` һәм `InvalidDotStream` үз эченә ала
