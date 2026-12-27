# mime_stream

Parser di flusso a passaggio singolo per RFC 5322 e MIME, costruttore di messaggi e macchina a stati per la trasparenza dei punti in SMTP.

Progettato per la catena di ricezione, indicizzazione e consegna delle e-mail: decodifica delle parole codificate senza espressioni regolari, analisi in flusso su qualsiasi confine di byte, localizzazione degli offset originali degli allegati, protezione dall'iniezione di intestazioni e de-duplicazione del raddoppio dei punti.

## Caratteristiche

- Macchina a stati a passaggio singolo e in flusso, che accetta l'alimentazione in blocchi di byte arbitrari con output identico a quello dell'analisi dell'intero pacchetto
- Estrae i campi dell'envelope, esegue il conteggio ciclico e genera un riassunto in testo semplice, troncato in modo sicuro ai confini dei caratteri UTF-8
- Registra con precisione gli intervalli di inizio e fine degli allegati `multipart` a più livelli nel flusso di byte originale, senza mettere in cache il corpo degli allegati
- Blocca rigorosamente le intestazioni singole eccessivamente lunghe, il superamento del limite totale di byte delle intestazioni e le nidificazioni troppo profonde
- Decodifica delle parole codificate RFC 2047 senza espressioni regolari, con supporto per Base64, Quoted-Printable e fusione degli spazi tra parole adiacenti
- Costruttore di messaggi RFC 5322 conforme allo standard, che blocca l'iniezione di CRLF nei nomi e nei valori delle intestazioni
- Macchina a stati per il raddoppio e la de-duplicazione dei punti in SMTP RFC 5321, senza allocazioni, che restituisce con precisione il numero di byte consumati

## Esempio d'uso

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Costruire un messaggio RFC 5322 conforme allo standard
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Alimentare il parser in flusso tramite piccoli blocchi
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Decodificare separatamente le parole codificate RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Andata e ritorno per il raddoppio e la de-duplicazione dei punti in SMTP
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

## Descrizione delle interfacce

- `ParserCfg`: configurazione dei limiti per l'analisi in flusso, include `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` e `max_snippet_byte`
- `MimeParser`: macchina a stati per l'analisi in flusso, fornisce `new`, `feed` e `finish`
- `ParsedMail`: risultato dell'analisi, include `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` e `attachment_li`
- `AttachmentMeta`: metadati dell'allegato, includono `part_idx`, `file_name`, `content_type`, `disposition`, `offset` e `len`
- `decode_rfc2047`: decodifica delle parole codificate RFC 2047 senza espressioni regolari, con conversioni sicure verso UTF-8, ASCII e ISO-8859-1
- `MailBuilder`: costruttore di messaggi RFC 5322, supporta `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` e `finish`
- `DotStuffer`: macchina a stati per il raddoppio dei punti in SMTP, fornisce `new`, `push` e `finish`
- `DotUnstuffer`: macchina a stati per la de-duplicazione dei punti in SMTP, fornisce `new` e `push`, restituisce un `DotStep` che indica se l'elaborazione è
- `Error`: enumerazione degli errori, che include `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` e `InvalidDotStream`
