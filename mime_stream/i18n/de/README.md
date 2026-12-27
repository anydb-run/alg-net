# mime_stream

Einweg-Streaming-RFC-5322- und MIME-Parser, Nachrichtenkonstruktor und SMTP-Zustandsmaschine für Punkt-Transparenz.

Für die E-Mail-Empfangs-, Indexierungs- und Zustellungsstrecke: Entkodung kodierter Wörter ohne reguläre Ausdrücke, streambasierte Analyse bei beliebigen Bytegrenzen, Lokalisierung des ursprünglichen Offsets von Anhängen, Schutz vor Header-Injektion sowie Punktverdopplung und -deduplizierung.

## Funktionen

- Einweg-Streaming-Zustandsmaschine mit endlicher Zustandsmenge, die die Zufuhr beliebiger Byteblöcke unterstützt und ein mit der Gesamtpaket-Analyse übereinstimmendes Ergebnis liefert.
- Extrahiert Umschlagfelder, Zählwerte und einen Klartext-Auszug; der Auszug wird sicher an UTF-8-Zeichengrenzen abgeschnitten.
- Zeichnet die Start- und Endpositionen mehrstufiger `multipart`-Anhänge im ursprünglichen Byte-Stream präzise auf, ohne den Anhangsinhalt zu puffern.
- Blockiert streng überlängige Einzel-Header, Überschreitungen der Gesamt-Header-Byteobergrenze und zu tiefe Verschachtelung.
- Entkodung von RFC-2047-kodierten Wörtern ohne reguläre Ausdrücke; unterstützt Base64, Quoted-Printable und das Zusammenfassen benachbarter Wörter über Leerzeichen.
- Konformer RFC-5322-Nachrichtenkonstruktor, der CRLF-Injektionen in Header-Namen und -Werten blockiert.
- Allokationsfreie SMTP-Zustandsmaschine gemäß RFC 5321 zur Punktverdopplung und -deduplizierung, die die genaue Anzahl der verbrauchten Bytes zurückgibt.

## Anwendungsbeispiel

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Eine konforme RFC-5322-Nachricht erstellen
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Den Parser schrittweise mit kleinen Blöcken versorgen
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC-2047-kodierte Wörter separat entschlüsseln
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP-Punktverdopplung und -deduplizierung im Hin- und Rückweg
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

## Schnittstellenbeschreibung

- `ParserCfg`: Konfiguration der Obergrenzen für die streambasierte Analyse, umfasst `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` und `max_snippet_byte`
- `MimeParser`: Zustandsmaschine für die streambasierte Analyse, bietet `new`, `feed` und `finish`
- `ParsedMail`: Analyseergebnis, enthält `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` und `attachment_li`
- `AttachmentMeta`: Anhangsmetadaten, enthält `part_idx`, `file_name`, `content_type`, `disposition`, `offset` und `len`
- `decode_rfc2047`: Entkodet RFC-2047-kodierte Wörter ohne reguläre Ausdrücke, unterstützt sichere Konvertierungen zwischen UTF-8, ASCII und ISO-8859-1
- `MailBuilder`: RFC-5322-Nachrichtenkonstruktor, unterstützt `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` und `finish`
- `DotStuffer`: SMTP-Zustandsmaschine zur Punktverdopplung, bietet `new`, `push` und `finish`
- `DotUnstuffer`: SMTP-Zustandsmaschine zur Punktdeduplizierung, bietet `new` und `push`, gibt `DotStep` zurück, der das Ende anzeigt sowie die Anzahl der verbrauchten Bytes
- `Error`: Fehleraufzählung, umfasst `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` und `InvalidDotStream`
