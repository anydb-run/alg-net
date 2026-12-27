# mime_stream

ଏକକ-ପାସ୍ ଷ୍ଟ୍ରିମିଂ RFC 5322 ଓ MIME ପାର୍ସର୍, ମେସେଜ୍ କନ୍ଷ୍ଟ୍ରକ୍ଟର ଏବଂ SMTP ଡଟ୍-ଟ୍ରାନ୍ସପାରେନ୍ସି ଷ୍ଟେଟ୍ ମେସିନ୍।

ଇମେଲ୍ ଗ୍ରହଣ, ଇଣ୍ଡେକ୍ସିଂ ଓ ଡେଲିଭରୀ ଲିଙ୍କ୍ ପାଇଁ; ଶୂନ୍ୟ ରେଗୁଲାର୍ ଏକ୍ସପ୍ରେସନ୍ ସହିତ ଏନ୍କୋଡେଡ୍ ଶବ୍ଦ ଡିକୋଡିଂ, ଯେକୌଣସି ବାଇଟ୍ ସୀମାରେ ଷ୍ଟ୍ରିମିଂ ପାର୍ସିଂ, ଆଟାଚ୍ମେଣ୍ଟର ମୂଳ ଅଫ୍ସେଟ୍ ଚିହ୍ନଟ, ହେଡର୍ ଇନଜେକ୍ସନ୍ ସୁରକ୍ଷା ଓ ଡଟ୍-ଡବଲିଂ ଦ୍ୱାରା ଡୁପ୍ଲିକେଟ୍ ଦୂରୀକରଣ।

## ବିଶେଷତ୍ୱ

- ଏକକ-ପାସ୍ ଷ୍ଟ୍ରିମିଂ ଫାଇନାଇଟ୍-ଷ୍ଟେଟ୍ ମେସିନ୍, ଯେକୌଣସି ବାଇଟ୍-ଚାଙ୍କି ଇନପୁଟ୍କୁ ସମର୍ଥନ କରେ, ଆଉଟପୁଟ୍ ସମ୍ପୂର୍ଣ୍ଣ ପ୍ୟାକେଟ୍ ପାର୍ସିଂ ସହିତ ସମତୁଲ୍ୟ
- ଏନଭେଲପ୍ ଫିଲ୍ଡ, ଲୁପ୍ କାଉଣ୍ଟର ଓ ପ୍ଲେନ୍-ଟେକ୍ସଟ୍ ସାରାଂଶ ନିଷ୍କାସନ କରେ; ସାରାଂଶକୁ UTF-8 ଅକ୍ଷର ସୀମା ଅନୁସାରେ ସୁରକ୍ଷିତ ଭାବେ କାଟାଯାଏ
- ମୂଳ ବାଇଟ୍ ଷ୍ଟ୍ରିମରେ ବହୁସ୍ତରୀୟ `multipart` ଆଟାଚ୍ମେଣ୍ଟର ଆରମ୍ଭ ଓ ଶେଷ ପରିସରକୁ ସଠିକ୍ ଭାବେ ରେକର୍ଡ କରେ, ଆଟାଚ୍ମେଣ୍ଟର ମୂଳ ବଡି କ୍ୟାଶ୍ କରେ ନାହିଁ
- ଅତି ଦୀର୍ଘ ଏକକ ହେଡର୍, ମୋଟ ହେଡର୍ ବାଇଟ
- ରେଗୁଲାର୍-ଏକ୍ସପ୍ରେସନ୍-ମୁକ୍ତ RFC 2047 ଏନ୍କୋଡେଡ୍-ୱାର୍ଡ ଡିକୋଡିଂ, Base64, Quoted-Printable ଏବଂ ପାଖାପାଖି ଶବ୍ଦର ଖାଲିସ୍ଥାନ ଫୋଲ୍ଡିଂ ସମର୍ଥନ
- ମାନକ RFC 5322 ମେସେଜ୍ ବୁଇଲ୍ଡର, ହେଡର ନାମ ଏବଂ ହେଡର ମୂଲ୍ୟରେ CRLF ଇଞ୍ଜେକ୍ସନକୁ ଅଟକାଏ
- ଜିରୋ-ଆଲୋକେସନ୍ SMTP RFC 5321 ଡଟ୍-ଷଟିଂ ଓ ଡଟ୍-ଅନଷଟିଂ ସ୍ଟେଟ୍ ମେସିନ୍, ସଠିକ୍ ଭାବରେ ବ୍ୟବହୃତ ବାଇଟ୍ ସଂଖ୍ୟା ଫେରାଏ

## ବ୍ୟବହାର ପ୍ରଦର୍ଶନ

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // ମାନକ RFC 5322 ମେସେଜ୍ ନିର୍ମାଣ
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // ଛୋଟ ଖଣ୍ଡରେ ଷ୍ଟ୍ରିମ୍ ଭାବରେ ପାର୍ସର୍‌କୁ ଫିଡ୍ କରନ୍ତୁ
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 ଏନ୍କୋଡେଡ୍-ୱାର୍ଡକୁ ସ୍ୱାଧୀନ ଭାବରେ ଡିକୋଡ୍ କରନ୍ତୁ
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP ଡଟ୍-ଷଟିଂ ଓ ଡଟ୍-ଅନଷଟିଂ ରାଉଣ୍ଡ-ଟ୍ରିପ୍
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

## ଇଣ୍ଟରଫେସ୍ ବିବରଣୀ

- `ParserCfg`: ଷ୍ଟ୍ରିମିଂ ପାର୍ସିଂର ସର୍ବାଧିକ ସୀମା ବିନ୍ୟାସ, `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` ଏବଂ `max_snippet_byte` ଅନ୍ତର୍ଭୁକ୍ତ
- `MimeParser`: ଷ୍ଟ୍ରିମିଂ ପାର୍ସିଂ ସ୍ଟେଟ୍ ମେସିନ୍, `new`, `feed`, `finish` ଯୋଗାଏ
- `ParsedMail`: ପାର୍ସିଂ ଫଳାଫଳ, `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` ଏବଂ `attachment_li` ଅନ୍ତର୍ଭୁକ୍ତ
- `AttachmentMeta`: ଆଟାଚମେଣ୍ଟ ମେଟାଡାଟା, `part_idx`, `file_name`, `content_type`, `disposition`, `offset` ଏବଂ `len` ଅନ୍ତର୍ଭୁକ୍ତ
- `decode_rfc2047`: ରେଗୁଲାର୍-ଏକ୍ସପ୍ରେସନ୍-ମୁକ୍ତ RFC 2047 ଏନ୍କୋଡେଡ୍-ୱାର୍ଡ ଡିକୋଡିଂ, UTF-8, ASCII ଓ ISO-8859-1ର ସୁରକ୍ଷିତ ରୂପାନ୍ତରଣ ସମର୍ଥନ
- `MailBuilder`: RFC 5322 ମେସେଜ୍ ବୁଇଲ୍ଡର, `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` ଏବଂ `finish` ସମର୍ଥନ
- `DotStuffer`: SMTP ଡଟ୍-ଷଟିଂ ସ୍ଟେଟ୍ ମେସିନ୍, `new`, `push`, `finish` ଯୋଗାଏ
- `DotUnstuffer`: SMTP ଡଟ୍-ଅନଷଟିଂ ସ୍ଟେଟ୍ ମେସିନ୍, `new`, `push` ଯୋଗାଏ, `DotStep` ଫେରାଏ ଯାହା ଶେଷ ହୋଇଛି କି ନାହିଁ ଏବଂ ବ୍ୟବହୃତ ବାଇଟ୍ ସଂଖ୍ୟା ସୂଚାଏ
- `Error`: ତ୍ରୁଟି ଏନୁମେରେସନ୍, `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` ଏବଂ `InvalidDotStream` ଅନ୍ତର୍ଭୁକ୍ତ
