# mime_stream

Single-pass streaming RFC 5322 and MIME parser, message builder, and SMTP dot-transparency state machine.

For email receiving, indexing, and delivery pipelines, it implements zero-regex encoded-word decoding, streaming parsing across arbitrary byte boundaries, raw offset localization for attachments, header-injection protection, and dot-stuffing/de-stuffing.

## Features

- Single-pass streaming finite-state machine supports feeding arbitrary byte chunks and produces output consistent with whole-message parsing
- Extracts envelope fields, loop counts, and plain-text snippet; snippets are safely truncated at UTF-8 character boundaries
- Accurately records the start and end offsets of multi-level `multipart` attachments in the raw byte stream without buffering attachment bodies
- Strictly rejects overly long single headers, total header byte limits exceeded, and excessive nesting depth
- Zero-regex RFC 2047 encoded-word decoding, supporting Base64, Quoted-Printable, and whitespace folding between adjacent words
- Canonical RFC 5322 message builder that blocks CRLF injection in header names and values
- Zero-allocation SMTP RFC 5321 dot-stuffing and de-stuffing state machine, returning the exact number of bytes consumed

## Usage Demo

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Construct a canonical RFC 5322 message
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Feed the parser in small streaming chunks
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Independently decode RFC 2047 encoded words
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP dot-stuffing and de-stuffing round trip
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

## API Reference

- `ParserCfg`: Streaming parser limit configuration, including `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth`, and `max_snippet_byte`
- `MimeParser`: Streaming parsing state machine, providing `new`, `feed`, and `finish`
- `ParsedMail`: Parsing result, including `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet`, and `attachment_li`
- `AttachmentMeta`: Attachment metadata, including `part_idx`, `file_name`, `content_type`, `disposition`, `offset`, and `len`
- `decode_rfc2047`: Zero-regex RFC 2047 encoded-word decoding, supporting safe conversion for UTF-8, ASCII, and ISO-8859-1
- `MailBuilder`: RFC 5322 message builder, supporting `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text`, and `finish`
- `DotStuffer`: SMTP dot-stuffing state machine, providing `new`, `push`, and `finish`
- `DotUnstuffer`: SMTP dot-destuffing state machine, providing `new` and `push`, returning `DotStep` to indicate whether the end has been reached and the number of bytes consumed
- `Error`: Error enum covering `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime`, and `InvalidDotStream`
