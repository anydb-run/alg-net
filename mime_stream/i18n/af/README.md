# mime_stream

’n Enkele-aanloop stromende RFC 5322- en MIME-ontleder, boodskapbouer en SMTP-punttransparante toestandsmasjien.

Gerig op die e-pos-ontvangs-, indeks- en afleweringsketting: ontkodering van gekodeerde terme sonder reguliere uitdrukkings, stroomontleding oor enige greepsgrens, lokalisering van oorspronklike bylagaatverskuiwings, beskerming teen kopinspuiting en puntdubbeling met dupliserverwydering.

## Kenmerke

- Enkelegang stroom-gebaseerde eindetoestandsmasjien wat invoer in blokke van enige greepsgrootte ondersteun; uitvoer stem ooreen met volledige pakketontleding
- Extraheer omslagvelde, lusentellings en suiwer-tekstopsomminge; die opsomming word veilig by UTF-8-karaktersgrense afgekap
- Neem presies die begin- en eindintervalle van meerlagige `multipart`-bylagaate in die oorspronklike greepstroom op, sonder om die bylagaatinhoud te kas
- Vang streng oormatige enkele koppe, oortredings van die totale kopgreplimiet en oormatig diep geneste strukture
- Reguliere-uitdrukkingsvrye RFC 2047-gekodeerde-terme-ontkodering, met ondersteuning vir Base64, Quoted-Printable en saamvouing van aangrensende terme se spasies
- Standaardvolledige RFC 5322-boodskapbouer wat CRLF-inspuiting in kopname en kopwaardes vang
- Toewysingsvrye SMTP RFC 5321-puntdubbeling- en dupliserverwyderingstoestandsmasjien wat die presiese aantal verbruikte grepe teruggee

## Gebruiksdemonstrasie

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Bou 'n standaardvolledige RFC 5322-boodskap
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Voer die ontleder stroomsgewys in klein blokke in
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Ontkodeer RFC 2047-gekodeerde terme afsonderlik
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP-puntdubbeling en dupliserverwydering heen en weer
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

## Koppelvlakbeskrywing

- `ParserCfg`: Konfigurasie vir stroomontledingslimiete, insluitend `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` en `max_snippet_byte`
- `MimeParser`: Toestandsmasjien vir stroomontleding, met `new`, `feed` en `finish`
- `ParsedMail`: Ontledingsresultaat, insluitend `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` en `attachment_li`
- `AttachmentMeta`: Bylagaatmetadata, insluitend `part_idx`, `file_name`, `content_type`, `disposition`, `offset` en `len`
- `decode_rfc2047`: Reguliere-uitdrukkingsvrye ontkodering van RFC 2047-gekodeerde terme, met veilige omskakeling tussen UTF-8, ASCII en ISO-8859-1
- `MailBuilder`: RFC 5322-boodskapbouer, met ondersteuning vir `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` en `finish`
- `DotStuffer`: SMTP-puntdubbelingstoestandsmasjien, met `new`, `push` en `finish`
- `DotUnstuffer`: SMTP-puntdupliserverwyderingstoestandsmasjien, met `new` en `push`, gee `DotStep` terug om aan te dui of dit voltooi is en die aantal verbruikte grepe
- `Error`: Foutoplysing wat `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` en `InvalidDotStream` insluit
