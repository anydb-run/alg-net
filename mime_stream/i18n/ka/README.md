# mime_stream

ერთჯერადი ნაკადური RFC 5322 და MIME ანალიზატორი, შეტყობინების კონსტრუქტორი და SMTP წერტილის გამჭვირვალობის მდგომარეობის ავტომატი.

ელფოსტის მიღების, ინდექსირებისა და მიწოდების ჯაჭვისთვის: რეგულარული გამოსახულების გარეშე კოდირებული სიტყვების დეკოდირება, ნებისმიერი ბაიტის საზღვარზე ნაკადური ანალიზი, დამატების საწყისი offset-ის დადგენა, header-ში ინექციისგან დაცვა და წერტილის გაორმაგების დუბლირების მოცილება.

## მახასიათებლები

- ერთჯერადი ნაკადური შეზღუადად მდგომარეობის ავტომატი, რომელიც მხარს უჭერს ნებისმიერი ბაიტური ცხრის კვებას; შედეგი მთლიანი პაკეტის ანალიზთან შესაბამისია
- ამოიღება envelope-ის ველები, ციკლის რაოდენობა და მხოლოდ ტექსტური რეზიუმე; რეზიუმე UTF-8-ის სიმბოლოს საზღვარზე უსაფრთხოდ დაკვეთა
- ზუსტად აწერლობს მრავალშრიანი `multipart` დამატებების საწყის და საბოლოო შუალედს დასაწყის ბაიტურ ნაკადში; დამატების სხეულს კეში არ ინახავს
- მკაცრად ბლოკავს გრძელ ერთეულ header-ს, header-ების ჯამური ბაიტური ზღვრის გადაჭარბებასა და ღრმა ჩახლართულობას
- რეგულარული გამოსახულების გარეშე RFC 2047 კოდირებული სიტყვების დეკოდირება; მხარს უჭერს Base64-ს, Quoted-Printable-სა და მეზობელი სიტყვების ცარიელი სივრცის შეკრებას
- სტანდარტიზებული RFC 5322 შეტყობინების კონსტრუქტორი; ბლოკავს CRLF ინექციას header-ის სახელსა და მნიშვნელობაში
- ალოკაციის გარეშე SMTP RFC 5321 წერტილის გაორმაგებისა და დუბლირების მოცილების მდგომარეობის ავტომატი; ზუსტად აბრუნებს მოხმარებული ბაიტების რაოდენობას

## გამოყენების მაგალითები

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // სტანდარტიზებული RFC 5322 შეტყობინების აწყობა
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // პატარა ბლოკებად ნაკადურად კვებავს ანალიზატორს
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 კოდირებულ სიტყვას დამოუკიდებლად ადეკოდირებს
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP წერტილის გაორმაგებისა და დუბლირების მოცილების round-trip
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

## ინტერფეისის აღწერა

- `ParserCfg`: ნაკადური ანალიზის ზღვრული კონფიგურაცია, რომელიც შეიცავს `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` და `max_snippet_byte`
- `MimeParser`: ნაკადური ანალიზის მდგომარეობის ავტომატი; უზრუნველყოფს `new`, `feed` და `finish`
- `ParsedMail`: ანალიზის შედეგი; შეიცავს `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` და `attachment_li`
- `AttachmentMeta`: დამატების მეტამონაცემები; შეიცავს `part_idx`, `file_name`, `content_type`, `disposition`, `offset` და `len`
- `decode_rfc2047`: RFC 2047 კოდირებული სიტყვების დეკოდირება რეგულარული გამოსახულების გარეშე; მხარს უჭერს UTF-8, ASCII და ISO-8859-1-ის უსაფრთხო კონვერტაციას
- `MailBuilder`: RFC 5322 შეტყობინების კონსტრუქტორი; მხარს უჭერს `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` და `finish`
- `DotStuffer`: SMTP წერტილის გაორმაგების მდგომარეობის ავტომატი; უზრუნველყოფს `new`, `push` და `finish`
- `DotUnstuffer`: SMTP წერტილის დუბლირების მოცილების მდგომარეობის ავტომატი; უზრუნველყოფს `new`, `push` და `DotStep`, რომელიც მიუთითებს დასრულებისა და მოხმარებული ბაიტების რაოდენობაზე
- `Error`: შეცდომების ენუმერაცია; მოიცავ `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` და `InvalidDotStream`
