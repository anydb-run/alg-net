# mime_stream

Isang single-pass streaming RFC 5322 at MIME parser, message builder, at SMTP dot-transparent state machine.

Para sa email reception, indexing, at delivery pipeline; zero-regex encoded word decoding, arbitrary byte boundary streaming parsing, attachment original offset location, header injection protection, at dot doubling deduplication.

## Mga tampok

- Single-pass streaming finite state machine na sumusuporta sa anumang byte chunk feeding; ang output ay pantay sa buong-packet parsing
- Kinukuha ang envelope fields, loop count, at plain-text summary; ang summary ay ligtas na pinuputol sa UTF-8 character boundary
- Tumpak na itinatala ang simula at wakas na interval ng multi-level `multipart` attachments sa orihinal na byte stream, nang walang pag-cache ng attachment body
- Mahigpit na hinaharang ang over-length single header, total header byte limit, at over-deep nesting
- Zero-regex RFC 2047 encoded word decoding, na sumusuporta sa Base64, Quoted-Printable, at whitespace folding ng magkakatabing salita
- Standard na RFC 5322 message builder na humaharang sa CRLF injection sa header name at header value
- Zero-allocation SMTP RFC 5321 dot doubling at deduplication state machine na tumpak na nagbabalik ng bilang ng mga na-consume na byte

## Halimbawa ng paggamit

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Bumuo ng standard na RFC 5322 message
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Pakainin ang parser nang streaming sa maliliit na chunk
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Hiwalay na i-decode ang RFC 2047 encoded word
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP dot doubling at deduplication round-trip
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

## Paglalarawan ng interface

- `ParserCfg`: Configuration para sa streaming parsing limits, kabilang ang `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth`, at `max_snippet_byte`
- `MimeParser`: Streaming parsing state machine na nagbibigay ng `new`, `feed`, at `finish`
- `ParsedMail`: Resulta ng parsing, kabilang ang `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet`, at `attachment_li`
- `AttachmentMeta`: Metadata ng attachment, kabilang ang `part_idx`, `file_name`, `content_type`, `disposition`, `offset`, at `len`
- `decode_rfc2047`: Zero-regex decoding ng RFC 2047 encoded word, na sumusuporta sa ligtas na conversion ng UTF-8, ASCII, at ISO-8859-1
- `MailBuilder`: RFC 5322 message builder, na sumusuporta sa `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text`, at `finish`
- `DotStuffer`: SMTP dot doubling state machine na nagbibigay ng `new`, `push`, at `finish`
- `DotUnstuffer`: SMTP dot deduplication state machine na nagbibigay ng `new` at `push`, nagbabalik ng `DotStep` na nagpapakita kung tapos na at ang bilang ng mga na-consume na byte
- `Error`: Error enumeration na sumasaklaw sa `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime`, at `InvalidDotStream`
