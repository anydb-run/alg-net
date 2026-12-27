# mime_stream

Ροϊκός αναλυτής RFC 5322 και MIME, κατασκευαστής μηνυμάτων και μηχανές κατάστασης διαφάνειας τελείων SMTP σε μία διέλευση.

Προσανατολισμένο στη λήψη, την ευρετηρίαση και την παράδοση μηνυμάτων· αποκωδικοποίηση κωδικοποιημένων λέξεων χωρίς κανονικές εκφράσεις, ροϊκή ανάλυση σε οποιοδήποτε όριο byte, εντοπισμός αρχικών μετατοπίσεων συνημμένων, προστασία από έγχυση κεφαλίδων και αφαίρεση διπλών τελείων.

## Χαρακτηριστικά

- Μηχανές πεπερασμένων καταστάσεων ροϊκής σε μία διέλευση, με υποστήριξη εισαγωγής σε τμήματα οποιουδήποτε μεγέθους byte, που παράγουν αποτέλεσμα συμβατό με την ανάλυση ολόκληρου του πακέτου
- Εξαγωγή πεδίων φακέλου, καταμέτρηση επαναλήψεων και περίληψη σε καθαρό κείμενο, με ασφαλή περικοπή σε όρια χαρακτήρων UTF-8
- Ακριβής καταγραφή διαστημάτων έναρξης-λήξης συνημμένων πολλαπλών επιπέδων `multipart` στη ροή αρχικών byte, χωρίς προσωρινή αποθήκευση περιεχομένου συνημμένων
- Αυστηρή παρεμπόδιση υπερβολικά μακριών μεμονωμένων κεφαλίδων, σπάσματος συνολικού ορίου byte κεφαλίδων και υπερβολικά βαθιών εσωτερικεύσεων
- Αποκωδικοποίηση κωδικοποιημένων λέξεων RFC 2047 χωρίς κανονικές εκφράσεις, με υποστήριξη Base64, Quoted-Printable και συγχώνευση λευκού χώρου μεταξύ διπλανών όρων
- Κανονικοποιημένος κατασκευαστής μηνυμάτων RFC 5322, που παρεμποδίζει έγχυση CRLF σε ονόματα και τιμές κεφαλίδων
- Μηχανές κατάστασης διπλασιασμού και αφαίρεσης τελείων SMTP RFC 5321 χωρίς κατανομή μνήμης, που επιστρέφουν με ακρίβεια τον αριθμό καταναλωμένων byte

## Παράδειγμα χρήσης

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Δημιουργία κανονικού μηνύματος RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Ροϊκή εισαγωγή στο αναλυτή σε μικρά τμήματα
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Ανεξάρτητη αποκωδικοποίηση κωδικοποιημένων λέξεων RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Διπλασιασμός και αφαίρεση τελείων SMTP σε αμφίδρομη διαδικασία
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

## Περιγραφή διεπαφών

- `ParserCfg`: Ρυθμίσεις ορίων για ροϊκή ανάλυση, που περιλαμβάνουν `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` και `max_snippet_byte`
- `MimeParser`: Μηχανή κατάστασης ροϊκής ανάλυσης, που παρέχει `new`, `feed`, `finish`
- `ParsedMail`: Αποτέλεσμα ανάλυσης, που περιλαμβάνει `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` και `attachment_li`
- `AttachmentMeta`: Μεταδεδομένα συνημμένου, που περιλαμβάνουν `part_idx`, `file_name`, `content_type`, `disposition`, `offset` και `len`
- `decode_rfc2047`: Αποκωδικοποίηση χωρίς κανονικές εκφράσεις κωδικοποιημένων λέξεων RFC 2047, με υποστήριξη ασφαλούς μετατροπής UTF-8, ASCII και ISO-8859-1
- `MailBuilder`：Κατασκευαστής μηνυμάτων RFC 5322, που υποστηρίζει τα `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` και `finish`
- `DotStuffer`：Μηχανή καταστάσεων διπλασιασμού τελείων SMTP, που παρέχει τα `new`, `push`, `finish`
- `DotUnstuffer`：Μηχανή καταστάσεων αφαίρεσης διπλών τελείων SMTP, που παρέχει τα `new` και `push`, και επιστρέφει `DotStep` που υποδεικνύει τον τερματισμό και τα καταναλωμένα οκτάδα
- `Error`：Απαρίθμηση σφαλμάτων, που περιλαμβάνει τα `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` και `InvalidDotStream`
