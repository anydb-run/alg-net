# mime_stream

Бір өтуді ағындық RFC 5322 және MIME талдаушысы, хабарлама құрастырғышы және SMTP нүкте мөлдірдік күй машинасы.

Пошта қабылдау, индекстеу және жеткізу тізбегіне арналған; нөлдік регулярлық өрнектер арқылы кодталған сөздерді шешу, кез келген байт шекарасында ағындық талдау, қосымшалардың бастапқы офсетін анықтау, басқосаларға код енгізуден қорғау және нүктелерді екі еселеп-қайталанудан тазалау.

## Ерекшеліктер

- Бір өтуді ағындық шектеулі күй машинасы — кез келген байт көлеміндегі блоктарды ағындық қабылдайды, нәтижесі бүтін хабарламаны талдаумен дәл сәйкес келеді
- Конверт өрістерін, цикл санағын және жай мәтіндік қорытындыны шығарады; қорытынды UTF-8 таңба шекарасы бойынша қауіпсіз қысқартылады
- Көп деңгейлі `multipart` қосымшаларының бастапқы байт ағынындағы басталу-аяқталу аралықтарын дәл жазып алады, қосымша мәтінін кэштемейді
- Өте ұзын жекелеген басқосаларды, басқосалардың жалпы байт шегінен асуын және тым терең қабатталуды қатаң бөгедейді
- Нөлдік регулярлық өрнектермен RFC 2047 кодталған сөздерін шешеді; Base64, Quoted-Printable және қатар келген сөздер арасындағы бос орындарды біріктіруді қолдайды
- Стандартқа сәйкес RFC 5322 хабарлама құрастырғышы; басқоса атаулары мен мәндеріне CRLF енгізуді бөгедейді
- Қосымша бөлуінсіз SMTP RFC 5321 нүктелерді екі еселеу және қайталанудан тазалау күй машинасы; тұтынылған байттар санын дәл қайтарады

## Қолдану мысалы

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Стандартқа сәйкес RFC 5322 хабарламасын құрастыру
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Талдаушыға кішкене блоктармен ағындық түрде беру
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 кодталған сөздерін дербес шешу
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP нүктелерді екі еселеу және қайталанудан тазалау — алдыңғы-артқы цикл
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

## Интерфейстер сипаттамасы

- `ParserCfg` — ағындық талдау шектерінің конфигурациясы; `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` және `max_snippet_byte` өрістерін қамтиды
- `MimeParser` — ағындық талдау күй машинасы; `new`, `feed`, `finish` әдістерін ұсынады
- `ParsedMail` — талдау нәтижесі, `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` және `attachment_li` қамтиды
- `AttachmentMeta` — қосымша метадеректері, `part_idx`, `file_name`, `content_type`, `disposition`, `offset` және `len` қамтиды
- `decode_rfc2047` — regex-сіз RFC 2047 кодталған сөздерді декодтау, UTF-8, ASCII және ISO-8859-1 қауіпсіз түрлендіруді қолдайды
- `MailBuilder` — RFC 5322 хабарламасын құрастырушы, `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` және `finish` қолдайды
- `DotStuffer` — SMTP нүктелерін екі еселеу күй машинасы, `new`, `push`, `finish` ұсынады
- `DotUnstuffer` — SMTP нүктелерін қайталамау күй машинасы, `new`, `push` ұсынады, аяқталуын және тұтынылған байт санын көрсететін `DotStep` қайтарады
- `Error` — қате enum-ы, `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` және `InvalidDotStream` қамтиды
