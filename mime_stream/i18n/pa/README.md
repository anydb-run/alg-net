# mime_stream

ਇੱਕੋ-ਪਾਸ ਸਟ੍ਰੀਮਿੰਗ RFC 5322 ਅਤੇ MIME ਪਾਰਸਰ, ਮੈਸੇਜ ਭੰਡਾਰਕ ਅਤੇ SMTP ਡਾਟ-ਡਾਬਲਿੰਗ ਟ੍ਰਾਂਸਪੈਰੈਂਟ ਸਟੇਟ ਮਸ਼ੀਨ।

ਈਮੇਲ ਪ੍ਰਾਪਤੀ, ਇੰਡੈਕਸਿੰਗ ਅਤੇ ਡਿਲਿਵਰੀ ਲੰਕ ਲਈ, ਜ਼ੀਰੋ ਰੈਗੂਲਰ ਐਕਸਪ੍ਰੈਸ਼ਨ ਨਾਲ ਕੋਡਿੰਗ-ਵਰਡ ਡੀਕੋਡਿੰਗ, ਕਿਸੇ ਵੀ ਬਾਈਟ ਬਾਊਂਡਰੀ ਉੱਤੇ ਸਟ੍ਰੀਮਿੰਗ ਪਾਰਸਿੰਗ, ਐਟੈਚਮੈਂਟ ਮੂਲ ਆਫ਼ਸੈੱਟ ਲੋਕੇਸ਼ਨ, ਹੈੱਡਰ ਇੰਜੈਕਸ਼ਨ ਪ੍ਰਤਿਰੋਧਨ ਅਤੇ ਡਾਟ-ਡਾਬਲਿੰਗ ਡਿਡੁਪਲੀਕੇਸ਼ਨ।

## ਵਿਸ਼ੇਸ਼ਤਾਵਾਂ

- ਇੱਕੋ-ਪਾਸ ਸਟ੍ਰੀਮਿੰਗ ਫਾਈਨਾਈਟ ਸਟੇਟ ਮਸ਼ੀਨ, ਕਿਸੇ ਵੀ ਬਾਈਟ ਚੰਕ ਫੀਡਿੰਗ ਦਾ ਸਮਰਥਨ, ਆਉਟਪੁੱਟ ਪੂਰੇ ਪੈਕੇਟ ਪਾਰਸਿੰਗ ਨਾਲ ਇਕਸਰ
- ਐਨਵੈਲਪ ਫੀਲਡ, ਲੂਪ ਕਾਊਂਟ ਅਤੇ ਪਲੇਨ-ਟੈਕਸਟ ਸੰਖੇਪ ਕੱਢਦਾ ਹੈ, ਸੰਖੇਪ ਨੂੰ UTF-8 ਕੈਰੈਕਟਰ ਬਾਊਂਡਰੀ ਉੱਤੇ ਸੁਰੱਖਿਅਤ ਤੌਰ ’ਤੇ ਕੱਟਿਆ ਜਾਂਦਾ ਹੈ
- ਬਹੁ-ਪੱਧਰੀ `multipart` ਐਟੈਚਮੈਂਟਾਂ ਦੇ ਮੂਲ ਬਾਈਟ ਸਟ੍ਰੀਮ ਵਿੱਚ ਸ਼ੁਰੂ ਅਤੇ ਅੰਤ ਦੇ ਅੰਤਰਾਲਾਂ ਨੂੰ ਸਟੀਕਤਾ ਨਾਲ ਰਿਕਾਰਡ ਕਰਦਾ ਹੈ, ਐਟੈਚਮੈਂਟ ਬਾਡੀ ਨੂੰ ਕੈਸ਼ ਨਹੀਂ ਕਰਦਾ
- ਬਹੁਤ ਲੰਮੇ ਇੱਕ-ਹੈੱਡਰ, ਕੁੱਲ ਹੈੱਡਰ ਬਾਈਟ ਸੀਮਾ ਅਤੇ ਬਹੁ-ਡੂੰਘੀ ਨੈਸਟਿੰਗ ਨੂੰ ਸਖ਼ਤ ਨਾਲ ਬਲਾਕ ਕਰਦਾ ਹੈ
- ਜ਼ੀਰੋ ਰੈਗੂਲਰ ਐਕਸਪ੍ਰੈਸ਼ਨ RFC 2047 ਕੋਡਿੰਗ-ਵਰਡ ਡੀਕੋਡਿੰਗ, Base64, Quoted-Printable ਅਤੇ ਕਿਰਦਾਰੀ ਵਰਡਾਂ ਦੇ ਵੈੱਟ-ਸਪੇਸ ਫੋਲਡਿੰਗ ਦਾ ਸਮਰਥਨ
- ਮਿਆਰੀ RFC 5322 ਮੈਸੇਜ ਭੰਡਾਰਕ, ਹੈੱਡਰ ਨਾਮ ਅਤੇ ਹੈੱਡਰ ਮੁੱਲ ਵਿੱਚ CRLF ਇੰਜੈਕਸ਼ਨ ਨੂੰ ਬਲਾਕ ਕਰਦਾ ਹੈ
- ਜ਼ੀਰੋ-ਐਲਾਕੇਸ਼ਨ SMTP RFC 5321 ਡਾਟ-ਡਾਬਲਿੰਗ ਅਤੇ ਡਿਡੁਪਲੀਕੇਸ਼ਨ ਸਟੇਟ ਮਸ਼ੀਨ, ਖਪਤ ਕੀਤੇ ਬਾਈਟਾਂ ਦੀ ਗਿਣਤੀ ਸਟੀਕਤਾ ਨਾਲ ਵਾਪਸ ਕਰਦਾ ਹੈ

## ਵਰਤੋਂ ਪ੍ਰਦਰਸ਼ਨ

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // ਮਿਆਰੀ RFC 5322 ਮੈਸੇਜ ਬਣਾਓ
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // ਛੋਟੇ ਚੰਕਾਂ ਵਿੱਚ ਸਟ੍ਰੀਮਿੰਗ ਤੌਰ ’ਤੇ ਪਾਰਸਰ ਨੂੰ ਫੀਡ ਕਰੋ
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 ਕੋਡਿੰਗ-ਵਰਡ ਨੂੰ ਵੱਖਰੇ ਤੌਰ ’ਤੇ ਡੀਕੋਡ ਕਰੋ
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP ਡਾਟ-ਡਾਬਲਿੰਗ ਅਤੇ ਡਿਡੁਪਲੀਕੇਸ਼ਨ ਰਾਊਂਡ-ਟ੍ਰਿੱਪ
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

## ਇੰਟਰਫੇਸ ਵੇਰਵਾ

- `ParserCfg`: ਸਟ੍ਰੀਮਿੰਗ ਪਾਰਸਿੰਗ ਦੇ ਊਪਰੀ ਸੀਮਾਵਾਂ ਦੀ ਕਨਫਿਗ, `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` ਅਤੇ `max_snippet_byte` ਸ਼ਾਮਲ ਹਨ
- `MimeParser`: ਸਟ੍ਰੀਮਿੰਗ ਪਾਰਸਿੰਗ ਸਟੇਟ ਮਸ਼ੀਨ, `new`, `feed`, `finish` ਪ੍ਰਦਾਨ ਕਰਦੀ ਹੈ
- `ParsedMail`: ਪਾਰਸਿੰਗ ਨਤੀਜਾ, `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` ਅਤੇ `attachment_li` ਸ਼ਾਮਲ ਹਨ
- `AttachmentMeta`: ਐਟੈਚਮੈਂਟ ਮੈਟਾਡਾਟਾ, `part_idx`, `file_name`, `content_type`, `disposition`, `offset` ਅਤੇ `len` ਸ਼ਾਮਲ ਹਨ
- `decode_rfc2047`: ਜ਼ੀਰੋ ਰੈਗੂਲਰ ਐਕਸਪ੍ਰੈਸ਼ਨ ਨਾਲ RFC 2047 ਕੋਡਿੰਗ-ਵਰਡ ਡੀਕੋਡਿੰਗ, UTF-8, ASCII ਅਤੇ ISO-8859-1 ਸੁਰੱਖਿਅਤ ਰੂਪਾਂਤਰਣ ਦਾ ਸਮਰਥਨ
- `MailBuilder`: RFC 5322 ਮੈਸੇਜ ਭੰਡਾਰਕ, `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` ਅਤੇ `finish` ਦਾ ਸਮਰਥਨ
- `DotStuffer`: SMTP ਡਾਟ-ਡਾਬਲਿੰਗ ਸਟੇਟ ਮਸ਼ੀਨ, `new`, `push`, `finish` ਪ੍ਰਦਾਨ ਕਰਦੀ ਹੈ
- `DotUnstuffer`: SMTP ਡਾਟ-ਡਿਡੁਪਲੀਕੇਸ਼ਨ ਸਟੇਟ ਮਸ਼ੀਨ, `new`, `push` ਪ੍ਰਦਾਨ ਕਰਦੀ ਹੈ, `DotStep` ਵਾਪਸ ਕਰਦੀ ਹੈ ਜੋ ਦਰਸਾਉਂਦਾ ਹੈ ਕਿ ਕੀ ਅੰਤ ਹੋਇਆ ਅਤੇ ਕਿੰਨੇ ਬਾਈਟ ਖਪਤ ਹੋਏ
- `Error`: ਟੁੱਟੀ ਐਨਿਊਮ, `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` ਅਤੇ `InvalidDotStream` ਸ਼ਾਮਲ ਹਨ
