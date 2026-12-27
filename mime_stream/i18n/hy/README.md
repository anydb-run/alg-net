# mime_stream

Մեկանցում հոսքային RFC 5322 և MIME վերլուծիչ, հաղորդագրության կառուցիչ և SMTP կետերի թափանցիկ վիճակային մեքենա։

Նախատեսված է էլ. փոստի ընդունման, ինդեքսավորման և առաքման շղումի համար. առանց կանոնավոր արտահայտությունների իրականացնում է կոդավորված բառերի ապակոդավորում, կամայական բայթային սահմանների հոսքային վերլուծում, կցորդների սկզբնական շեղումների որոշում, գլխավորների ներարկման պաշտպանություն և կետերի կրկնապատկմամբ կրկնությունների վերացում։

## Հատկություններ

- Մեկանցում հոսքային վերջավոր վիճակային մեքենա, որն աջակցում է կամայական բայթային կտորներով մատակարարմանը և տալիս ամբողջական փաթեթի վերլուծությանը համարժեք արդյունք
- Առանձնացնում է ծածկագրի դաշտերը, ցիկլերի հաշվարկը և պարզ տեքստի ամփոփագիրը. ամփոփագիրն ապահով կերպով կրճատվում է UTF-8 կերպարների սահմաններով
- Ճշգրիտ գրանցում է բազմահարկ `multipart` կցորդների սկզբնական և վերջնական հատվածները սկզբնական բայթային հոսքում, առանց կցորդի բովանդակությունը կաշառելու
- Խիստ խոչընդոտում է գերերկար մեկ գլխավորին, գլխավորների ընդհանուր բայթերի սահմանաչափին և չափազանց խոր ներդրմանը
- Առանց կանոնավոր արտահայտությունների RFC 2047 կոդավորված բառերի ապակոդավորում, աջակցում է Base64, Quoted-Printable և հարևան բառերի բացատների միաձուլմանը
- Ստանդարտացված RFC 5322 հաղորդագրության կառուցիչ, խոչընդոտում է CRLF ներարկմանը գլխավորների անուններում և արժեքներում
- Առանց հատկացումների SMTP RFC 5321 կետերի կրկնապատկման և կրկնությունների վերացման վիճակային մեքենա, ճշգրիտ վերադարձնում է սպառված բայթերի քանակը

## Օգտագործման օրինակ

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Ստանդարտ RFC 5322 հաղորդագրության կառուցում
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Տվյալների հոսքային մատակարարում վերլուծիչին փոքր կտորներով
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 կոդավորված բառերի առանձին ապակոդավորում
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP կետերի կրկնապատկում և կրկնությունների վերացում՝ արտադարձ երթով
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

## Միջերեսների նկարագրություն

- `ParserCfg`՝ հոսքային վերլուծության սահմանաչափերի կարգավորումներ, ներառում է `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` և `max_snippet_byte`
- `MimeParser`՝ հոսքային վերլուծության վիճակային մեքենա, ապահովում է `new`, `feed`, `finish`
- `ParsedMail`՝ վերլուծության արդյունք, ներառում է `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` և `attachment_li`
- `AttachmentMeta`՝ կցորդի մետատվյալներ, ներառում են `part_idx`, `file_name`, `content_type`, `disposition`, `offset` և `len`
- `decode_rfc2047`՝ առանց կանոնավոր արտահայտությունների RFC 2047 կոդավորված բառերի ապակոդավորում, աջակցում է UTF-8, ASCII և ISO-8859-1 ապահով փոխակերպումներին
- `MailBuilder`՝ RFC 5322 հաղորդագրության կառուցիչ, աջակցում է `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` և `finish`
- `DotStuffer`՝ SMTP կետերի կրկնապատկման վիճակային մեքենա, ապահովում է `new`, `push`, `finish`
- `DotUnstuffer`՝ SMTP կետերի կրկնությունների վերացման վիճակային մեքենա, ապահովում է `new`, `push`, վերադարձնում է `DotStep`՝ ցույց տալով, արդյունքը վերջանացել է մե, և սպառված բայթերի քանակը
- `Error`՝ սխալների հաշվետու, ներառում է `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` և `InvalidDotStream`
