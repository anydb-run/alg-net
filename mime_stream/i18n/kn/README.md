# mime_stream

ಏಕ-ಪಾಸ್ ಸ್ಟ್ರೀಮಿಂಗ್ RFC 5322 ಮತ್ತು MIME ಪಾರ್ಸರ್, ಸಂದೇಶ ನಿರ್ಮಾಪಕ ಮತ್ತು SMTP ಡಾಟ್ ಟ್ರ್ಯಾನ್ಸ್ಪರೆಂಟ್ ಸ್ಟೇಟ್ ಮೆಷಿನ್.

ಇಮೇಲ್ ಸ್ವೀಕಾರ, ಸೂಚ್ಯಂಕ ಮತ್ತು ವಿತರಣಾ ಸರಪಳಿಗಾಗಿ, ಶೂನ್ಯ ರೆಗ್ಯುಲರ್ ಎಕ್ಸ್‌ಪ್ರೆಷನ್‌ಗಳಿಂದ ಎನ್‌ಕೋಡೆಡ್ ವಾರ್ಡ್ ಡಿಕೋಡಿಂಗ್, ಯಾವುದೇ ಬೈಟ್ ಗಡಿ ಸ್ಟ್ರೀಮಿಂಗ್ ಪಾರ್ಸಿಂಗ್, ಅಟಾಚ್ಮೆಂಟ್ ಮೂಲ ಆಫ್‌ಸೆಟ್ ಲೋಕೇಶನ್, ಹೆಡರ್ ಇಂಜೆಕ್ಷನ್ ರಕ್ಷಣೆ ಮತ್ತು ಡಾಟ್ ಡಬ್ಬಿಂಗ್ ಡೀಡುಪ್ಲಿಕೇಷನ್.

## ವೈಶಿಷ್ಟ್ಯಗಳು

- ಏಕ-ಪಾಸ್ ಸ್ಟ್ರೀಮಿಂಗ್ ಫೈನಿಟ್ ಸ್ಟೇಟ್ ಮೆಷಿನ್; ಯಾವುದೇ ಬೈಟ್ ಚಂಕ್‌ಗಳನ್ನು ನೀಡಬಹುದು, ಔಟ್‌ಪುಟ್ ಪೂರ್ಣ ಪ್ಯಾಕೆಟ್ ಪಾರ್ಸಿಂಗ್‌ಗೆ ಸಮಾನ
- ಎನ್‌ವೆಲಪ್ ಫೀಲ್ಡ್‌ಗಳನ್ನು, ಲೂಪ್ ಕೌಂಟ್ ಮತ್ತು ಪ್ಲೇನ್ ಟೆಕ್ಸ್ಟ್ ಸಾರಾಂಶವನ್ನು ತೆಗೆದುಕೊಳ್ಳುತ್ತದೆ; ಸಾರಾಂಶವನ್ನು UTF-8 ಅಕ್ಷರ ಗಡಿಯಲ್ಲಿ ಸುರಕ್ಷಿತವಾಗಿ ಕಡಿತಗೊಳಿಸುತ್ತದೆ
- ಬಹು-ಮಟ್ಟದ `multipart` ಅಟಾಚ್ಮೆಂಟ್‌ಗಳ ಮೂಲ ಬೈಟ್ ಸ್ಟ್ರೀಮ್‌ನಲ್ಲಿ ಆರಂಭ ಮತ್ತು ಅಂತ್ಯ ವ್ಯಾಪ್ತಿಯನ್ನು ನಿಖರವಾಗಿ ದಾಖಲಿಸುತ್ತದೆ; ಅಟಾಚ್ಮೆಂಟ್ ಬಾಡಿ ಕ್ಯಾಶ್ ಮಾಡುವುದಿಲ್ಲ
- ಅತಿ ಉದ್ದದ ಏಕ-ಹೆಡರ್, ಒಟ್ಟು ಹೆಡರ್ ಬೈಟ್ ಮಿತಿ ಮೀರಿಸುವಿಕೆ ಮತ್ತು ಅತಿ ಆಳದ ನೆಸ್ಟಿಂಗ್‌ಗಳನ್ನು ಕಟ್ಟುನಿಟ್ಟಾಗಿ ತಡೆಯುತ್ತದೆ
- ಶೂನ್ಯ ರೆಗ್ಯುಲರ್ ಎಕ್ಸ್‌ಪ್ರೆಷನ್‌ಗಳಿಂದ RFC 2047 ಎನ್‌ಕೋಡೆಡ್ ವಾರ್ಡ್ ಡಿಕೋಡಿಂಗ್; Base64, Quoted-Printable ಮತ್ತು ಪಕ್ಕದ ವಾರ್ಡ್‌ಗಳ ಖಾಲಿ ಜಾಗ ಫೋಲ್ಡಿಂಗ್ ಬೆಂಬಲಿಸುತ್ತದೆ
- ಪ್ರಮಾಣಿತ RFC 5322 ಸಂದೇಶ ನಿರ್ಮಾಪಕ; ಹೆಡರ್ ಹೆಸರು ಮತ್ತು ಮೌಲ್ಯಗಳಲ್ಲಿನ CRLF ಇಂಜೆಕ್ಷನ್‌ಗಳನ್ನು ತಡೆಯುತ್ತದೆ
- ಶೂನ್ಯ-ಆಲೋಕನ SMTP RFC 5321 ಡಾಟ್ ಡಬ್ಬಿಂಗ್ ಮತ್ತು ಡೀಡುಪ್ಲಿಕೇಷನ್ ಸ್ಟೇಟ್ ಮೆಷಿನ್; ಬಳಸಲಾದ ಬೈಟ್ ಸಂಖ್ಯೆಯನ್ನು ನಿಖರವಾಗಿ ಹಿಂತಿರುಗಿಸುತ್ತದೆ

## ಬಳಕೆ ಪ್ರದರ್ಶನ

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // ಪ್ರಮಾಣಿತ RFC 5322 ಸಂದೇಶವನ್ನು ನಿರ್ಮಿಸಿ
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // ಸಣ್ಣ ಚಂಕ್‌ಗಳಲ್ಲಿ ಸ್ಟ್ರೀಮ್ ಮಾಡಿ ಪಾರ್ಸರ್‌ಗೆ ನೀಡಿ
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 ಎನ್‌ಕೋಡೆಡ್ ವಾರ್ಡ್‌ಗಳನ್ನು ಪ್ರತ್ಯೇಕವಾಗಿ ಡಿಕೋಡ್ ಮಾಡಿ
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP ಡಾಟ್ ಡಬ್ಬಿಂಗ್ ಮತ್ತು ಡೀಡುಪ್ಲಿಕೇಷನ್ ರೌಂಡ್-ಟ್ರಿಪ್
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

## ಇಂಟರ್‌ಫೇಸ್ ವಿವರಣೆ

- `ParserCfg`: ಸ್ಟ್ರೀಮಿಂಗ್ ಪಾರ್ಸಿಂಗ್ ಮಿತಿಗಳ ಸೆಟ್ಟಿಂಗ್; `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` ಮತ್ತು `max_snippet_byte` ಒಳಗೊಂಡಿದೆ
- `MimeParser`: ಸ್ಟ್ರೀಮಿಂಗ್ ಪಾರ್ಸಿಂಗ್ ಸ್ಟೇ
- `ParsedMail`：ವಿಶ್ಲೇಷಣೆ ಫಲಿತಾಂಶ, ಇದರಲ್ಲಿ `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` ಮತ್ತು `attachment_li` ಸೇರಿದೆ
- `AttachmentMeta`：ಅಟ್ಯಾಚ್‌ಮೆಂಟ್ ಮೆಟಾಡೇಟಾ, ಇದರಲ್ಲಿ `part_idx`, `file_name`, `content_type`, `disposition`, `offset` ಮತ್ತು `len` ಸೇರಿದೆ
- `decode_rfc2047`：ರಿಗ್ಯುಲರ್ ಎಕ್ಸ್‌ಪ್ರೆಶನ್‌ಗಳಿಲ್ಲದೆ RFC 2047 ಎನ್ಕೋಡೆಡ್ ಪದಗಳನ್ನು ಡಿಕೋಡ್ ಮಾಡುವುದು; UTF-8, ASCII ಮತ್ತು ISO-8859-1 ಗಳ ಸುರಕ್ಷಿತ ಪರಿವರ್ತನೆಯನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ
- `MailBuilder`：RFC 5322 ಸಂದೇಶ ನಿರ್ಮಾಪಕ; `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` ಮತ್ತು `finish` ಅನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ
- `DotStuffer`：SMTP ಡಾಟ್ ದ್ವಿಗುಣ ಸ್ಟೇಟ್‌ಮಷಿನ್; `new`, `push`, `finish` ಅನ್ನು ಒದಗಿಸುತ್ತದೆ
- `DotUnstuffer`：SMTP ಡಾಟ್ ಡಿಡ್ಯುಪ್ಲಿಕೇಷನ್ ಸ್ಟೇಟ್‌ಮಷಿನ್; `new`, `push` ಅನ್ನು ಒದಗಿಸುತ್ತದೆ, ಅಂತ್ಯವೇ ಆಗಿದೆ ಮತ್ತು ಎಷ್ಟು ಬೈಟ್ ಬಳಸಲಾಗಿದೆ ಎಂಬುದನ್ನು ಸೂಚಿಸುವ `DotStep` ಅನ್ನು ಹಿಂತೆರಿಸುತ್ತದೆ
- `Error`：ದೋಷ ಎನ್ಯೂಮರೇಷನ್; `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` ಮತ್ತು `InvalidDotStream` ಒಳಗೊಂಡಿದೆ
