# mime_stream

Vienreizēja plūsmas RFC 5322 un MIME parseris, ziņojumu konstruktors un SMTP punktu caurlaidības stāvokļu automāts.

Paredzēts e-pasta saņemšanas, indeksēšanas un piegādes ķēdei; bez regulārajām izteiksmēm ieviesta kodēto vārdu atšifrēšana, plūsmas parsēšana jebkurās baitu robežās, pielikumu sākotnējās novirzes noteikšana, galviņu ievietošanas aizsardzība un punktu dublēšanas novēršana.

## Iespējas

- Vienreizējas plūsmas galīgo stāvokļu automāts, kas atbalsta jebkura izmēra baitu bloku padevi; izvade atbilst vesela pakotnes parsēšanas rezultātam
- Iegūst aploksnes laukus, ciklu skaitītāju un tīrā teksta kopsavilkumu; kopsavilkums tiek droši apgriezts pēc UTF-8 rakstzīmju robežām
- Precīzi reģistrē vairāku līmeņu `multipart` pielikumu sākuma un beigu diapazonus sākotnējā baitu plūsmā, nekrājot pielikuma saturu
- Stingri bloķē pārāk garu atsevišķu galviņu, kopējā galviņu baitu limitu un pārāk dziļu ielikšanu
- Bez regulārajām izteiksmēm atšifrē RFC 2047 kodētos vārdus, atbalstot Base64, Quoted-Printable un blakus esošo vārdu tukšumu salikšanu
- Standartam atbilstošs RFC 5322 ziņojumu konstruktors, kas bloķē CRLF ievietošanu galviņu nosaukumos un vērtībās
- Bez atmiņas piesaites SMTP RFC 5321 punktu dublēšanas un atkārtojumu novēršanas stāvokļu automāts, kas precīzi atgriež patērēto baitu skaitu

## Lietošanas piemērs

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Konstruē standartam atbilstošu RFC 5322 ziņojumu
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Parsē plūsmā, pādot mazos blokos
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Atsevišķi atšifrē RFC 2047 kodētos vārdus
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP punktu dublēšanas un atkārtojumu novēršanas turp-atpakaļ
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

## Saskarnes apraksts

- `ParserCfg`: plūsmas parsēšanas limitu konfigurācija, kas ietver `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` un `max_snippet_byte`
- `MimeParser`: plūsmas parsēšanas stāvokļu automāts, kas nodrošina `new`, `feed` un `finish`
- `ParsedMail`: parsēšanas rezultāts, kas ietver `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` un `attachment_li`
- `AttachmentMeta`: pielikuma metadati, kas ietver `part_idx`, `file_name`, `content_type`, `disposition`, `offset` un `len`
- `decode_rfc2047`: bez regulārajām izteiksmēm atšifrē RFC 2047 kodētos vārdus, droši konvertējot uz UTF-8, ASCII un ISO-8859-1
- `MailBuilder`: RFC 5322 ziņojumu konstruktors, kas atbalsta `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` un `finish`
- `DotStuffer`: SMTP punktu dubultošanas stāvokļu automāts, kas nodrošina `new`, `push` un `finish`
- `DotUnstuffer`: SMTP punktu dubļu noņemšanas stāvokļu automāts, kas nodrošina `new` un `push` un atgriež `DotStep`, norādot, vai plūsma ir pabeigta, un apstrādāto baitu skaitu
- `Error`: kļūdu uzskaitījums, kas ietver `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` un `InvalidDotStream`
