# mime_stream

Analîzerê herikîna yekcarî yê RFC 5322 û MIME, avakerê pakêtan û makîneya rewşê ya şefafîya xalên SMTP.

Ji bo zincîra wergirtin, nîşankirin û radestkirina e-nameyan; bi bîna rêgezên asayî, vekirina peyvên kodkirî, analîza herikînê li ser sînorên bytean ên her cureyî, dîtina ofseta orîjînal a pêvekan, parastina li hember derxistina serşokan û dûrbûna xalên dubarekirî.

## Taybetmendî

- Makîneya rewşê ya herikînê ya yekcarî, piştgirî dide xwarina parçeyên bytean ên her cureyî; derketin bi analîza pakêta tevahî re lihevhatî ye.
- Qadên envelopê, hejmartina çerxî û kurtasiya nivîsa sade derxin; kurtasî li sînorên karakterên UTF-8 bi ewlehî qut dibe.
- Navbera destpêk û dawî ya pêvekên `multipart` ên pirastî di herikîna bytean a orîjînal de bi rastî tomar bike; naveroka pêvekê di bîra navxweyî de hilîne.
- Serşokên yekcarî yên pir dirêj, sînorê giştî yê byteên serşokan û navçûna pir kûr bi tundî asteng bike.
- Vekirina peyvên kodkirî yên RFC 2047 bêyî rêgezên asayî; piştgirî dide Base64, Quoted-Printable û kombûna valahiyên di navbera peyvên cîran de.
- Avakerê standard ê pakêtên RFC 5322; derxistina CRLF di nav navên serşokan û nirxên wan de asteng bike.
- Makîneya rewşê ya xal-duqatkirin û dûrbûna xalên SMTP li gorî RFC 5321 bê veqetandin; hejmara byteên xwarî bi rastî vegerîne.

## Nîşandana bikaranînê

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Pakêtek RFC 5322 ya standard ava bike
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Bi parçeyên biçûk bi herikînê bide analîzerê
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Peyvên kodkirî yên RFC 2047 bi serbixwe vekin
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Xal-duqatkirin û dûrbûna xalên SMTP bi vegerandinê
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

## Ravekirina navgînên API

- `ParserCfg`: Konfigurasyona sînorên analîza herikînê; `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` û `max_snippet_byte` dihewîne.
- `MimeParser`: Makîneya rewşê ya analîza herikînê; `new`, `feed` û `finish` pêşkêş dike.
- `ParsedMail`: Encama analîzê; `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` û `attachment_li` dihewîne.
- `AttachmentMeta`: Metadayên pêvekê; `part_idx`, `file_name`, `content_type`, `disposition`, `offset` û `len` dihewîne.
- `decode_rfc2047`: Peyvên kodkirî yên RFC 2047 bêyî rêgezên asayî vedike; veguherîna ewle ya UTF-8, ASCII û ISO-8859-1 piştgirî dike.
- `MailBuilder`: Avakerê pakêtên RFC 5322; `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` û `finish` piştgirî dike.
- `DotStuffer`: Makîneya rewşê ya xal-duqatkirina SMTP; `new`, `push` û `finish` pêşkêş dike.
- `DotUnstuffer`: Makîneya rewşê ya dûrbûna xalên SMTP; `new` û `push` pêşkêş dike û `DotStep` vedigerîne ku nîşan dide ka dawî hatiye gihîştin an na û hejmara byteên xwarî.
- `Error`: Enumerasyona xeletiyan; `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` û `InvalidDotStream` dihewîne.
