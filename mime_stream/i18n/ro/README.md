# mime_stream

Un parser, un constructor de mesaje și o mașină de stări pentru puncte SMTP, care procesează într-o singură trecere fluxuri RFC 5322 și MIME.

Pentru lanțul de primire, indexare și livrare a e-mailurilor, implementează fără expresii regulate decodificarea cuvintelor codificate, analiza în flux la orice graniță de octeți, localizarea offset-urilor originale ale atașamentelor, protecția împotriva injectării de antete și eliminarea duplicării punctelor.

## Caracteristici

- Mașină de stări finite care procesează într-o singură trecere, permițând introducerea octeților în blocuri de orice dimensiune, cu rezultate identice cu analiza pachetului complet
- Extrage câmpurile plicului, numără buclele și generează un rezumat în text simplu, trunchiat în siguranță la granițele de caractere UTF-8
- Înregistrează cu precizie intervalele de început și sfârșit ale atașamentelor `multipart` pe mai multe niveluri în fluxul original de octeți, fără a stoca în cache corpul atașamentelor
- Interzice strict antetele individuale prea lungi, depășirea limitei totale de octeți pentru antete și imbricarea excesivă
- Decodifică cuvintele codificate conform RFC 2047 fără expresii regulate, suportând Base64, Quoted-Printable și fuzionarea spațiilor albe dintre cuvintele adiacente
- Constructor de mesaje RFC 5322 conform standardelor, care interzice injectarea de CRLF în numele și valorile antetelor
- Mașină de stări fără alocări pentru duplicarea și eliminarea punctelor conform SMTP RFC 5321, returnând cu precizie numărul de octeți consumați

## Exemplu de utilizare

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Construiește un mesaj RFC 5322 conform standardelor
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Introdu fluxul în parser în blocuri mici
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Decodifică independent cuvintele codificate RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Duplicare și eliminare a punctelor în ambele sensuri pentru SMTP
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

## Descrierea interfețelor

- `ParserCfg`: configurație pentru limitele analizei în flux, incluzând `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` și `max_snippet_byte`
- `MimeParser`: mașină de stări pentru analiza în flux, oferind `new`, `feed` și `finish`
- `ParsedMail`: rezultatul analizei, incluzând `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` și `attachment_li`
- `AttachmentMeta`: metadate ale atașamentului, incluzând `part_idx`, `file_name`, `content_type`, `disposition`, `offset` și `len`
- `decode_rfc2047`: decodifică fără expresii regulate cuvintele codificate RFC 2047, suportând conversia sigură între UTF-8, ASCII și ISO-8859-1
- `MailBuilder`: constructor de mesaje RFC 5322, suportând `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` și `finish`
- `DotStuffer`: mașină de stări pentru duplicarea punctelor în SMTP, oferind `new`, `push` și `finish`
- `DotUnstuffer`: mașină de stări pentru eliminarea punctelor duplicate în SMTP, oferind `new` și `push`, returnând `DotStep` pentru a indica finalizarea și numărul de octeți consumați
- `Error`: enumerație de erori, acoperind `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` și `InvalidDotStream`
