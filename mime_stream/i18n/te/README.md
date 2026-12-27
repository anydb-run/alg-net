# mime_stream

ద్విపాస్ స్ట్రీమింగ్ RFC 5322 & MIME పార్సర్, సందేశ నిర్మాత & SMTP డాట్-ట్రాన్స్‌పరెన్స్ీ స్టేట్ మెషిన్.

ఈమెయిల్ రసీదీ, ఇండెక్సింగ్ & డెలివరీ పైప్‌లైన్ కోసం, రెగ్‌యూలర్ ఎక్స్‌ప్రెషన్‌ల లేని ఎన్‌కోడెడ్-వర్డ్ డీకోడింగ్, ఏదైనా బైట్ బౌండరీ స్ట్రీమింగ్ పార్సింగ్, అటాచ్‌మెంట్ రా ఓఫ్‌సెట్ గుర్తింపు, హెడర్ ఇంజెక్షన్ రక్షణ & డాట్-స్టఫింగ్ డీడప్.

## లక్షణాలు

- ద్విపాస్ స్ట్రీమింగ్ పరిమిత స్టేట్ మెషిన్, ఏదైనా బైట్ చంక్ ఫీడింగ్‌ను మద్దతిస్తుంది, అవుట్‌పుట్ పూర్తి ప్యాకెట్ పార్సింగ్‌తో సరిపోతుంది
- ఎన్‌వెల్ప్ ఫీల్డ్స్, లూప్ గణన & ప్లెయిన్-టెక్స్ట్ సమ్మరిని తీసుకోవడం, సమ్మరిని UTF-8 అక్షర సరిహద్దు వద్ద సేఫ్‌గా ట్రంక్ చేయడం
- బహు స్థాయి `multipart` అటాచ్‌మెంట్‌లను రా బైట్ స్ట్రీమ్‌లోని ప్రారంభ/ఆగాన్త శ్రేణులను ఖచ్చితంగా నమోదు చేయడం, అటాచ్‌మెంట్ బాడీని కాష్ చేయదు
- అతి పొడవైన ఒకే హెడర్, మొత్తం హెడర్ బైట్ పరిమితి మించడం & అతి లోతైన నెస్టింగ్‌ను కఠినంగా అడ్డుకోవడం
- రెగ్‌యూలర్ ఎక్స్‌ప్రెషన్‌ల లేని RFC 2047 ఎన్‌కోడెడ్-వర్డ్ డీకోడింగ్, Base64, Quoted-Printable & పాదకపద శూన్యత మడవడం మద్దతు
- నియమితమైన RFC 5322 సందేశ నిర్మాత, హెడర్ పేరు & విలువలలోని CRLF ఇంజెక్షన్‌ను అడ్డుకోవడం
- జీరో-అలొకేషన్ SMTP RFC 5321 డాట్-స్టఫింగ్ & డీడప్ స్టేట్ మెషిన్, ఖచ్చితంగా ఖర్చు అయిన బైట్ల సంఖ్యను తిరిగి ఇవ్వడం

## ఉపయోగ ప్రదర్శన

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // నియమితమైన RFC 5322 సందేశాన్ని నిర్మించడం
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // పార్సర్‌ను చిన్న చంక్‌లలో స్ట్రీమింగ్‌గా ఫీడ్ చేయడం
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 ఎన్‌కోడెడ్ వర్డ్‌లను స్వతంత్రంగా డీకోడ్ చేయడం
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP డాట్-స్టఫింగ్ & డీడప్ రౌండ్‌త్రిప్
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

## ఇంటర్‌ఫేస్ వివరణ

- `ParserCfg`: స్ట్రీమింగ్ పార్సింగ్ పరిమితి కాన్ఫిగరేషన్, `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` & `max_snippet_byte` చేత కలిగి ఉంది
- `MimeParser`: స్ట్రీమింగ్ పార్సింగ్ స్టేట్ మెషిన్, `new`, `feed`, `finish`ను అందిస్తుంది
- `ParsedMail`: పార్సింగ్ ఫలితం, `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` & `attachment_li` చేత కలిగి ఉంది
- `AttachmentMeta`: అటాచ్‌మెంట్ మెటాడేటా, `part_idx`, `file_name`, `content_type`, `disposition`, `offset` & `len` చేత కలిగి ఉంది
- `decode_rfc2047`: రెగ్‌యూలర్ ఎక్స్‌ప్రెషన్‌ల లేని RFC 2047 ఎన్‌కోడెడ్ వర్డ్ డీకోడింగ్, UTF-8, ASCII & ISO-8859-1 సేఫ్ ట్రాన్స్‌ఫర్ మద్దతు
- `MailBuilder`: RFC 5322 సందేశ నిర్మాత, `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` & `finish` మద్దతు
- `DotStuffer`: SMTP డాట్-స్టఫింగ్ స్టేట్ మెషిన్, `new`, `push`, `finish`ను అందిస్తుంది
- `DotUnstuffer`: SMTP డాట్-డ్యూప్లికేషన్ స్టేట్ మెషిన్, `new`, `push`ను అందిస్తుంది, `DotStep` తిరిగి ఇస్తుంది - అంతమైందా & ఖర్చు అయిన బైట్ల సంఖ్యను సూచిస్తుంది
- `Error`: ఎర్రర్ ఎనం, `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` & `InvalidDotStream` చేత కవర్ చేయబడుతుంది
