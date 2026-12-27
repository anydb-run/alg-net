# mime_stream

Jednoprzebiegowy strumieniowy parser RFC 5322 i MIME, konstruktor komunikatów oraz przezroczysta maszyna stanów dotowania SMTP.

Przeznaczony do łańcucha odbioru, indeksowania i dostarczania poczty; bez wyrażeń regularnych realizuje dekodowanie zakodowanych słów, strumieniowe parsowanie na dowolnych granicach bajtów, lokalizację surowych przesunięć załączników, ochronę przed wstrzykiwaniem nagłówków oraz deduplikację przez podwajanie kropek.

## Funkcje

- Jednoprzebiegowy strumieniowy automat skończony, obsługujący podawanie danych w blokach o dowolnej liczbie bajtów; wynik zgodny z parsowaniem całego pakietu.
- Wyodrębnia pola koperty, liczbę pętli oraz streszczenie w czystym tekście; streszczenie bezpiecznie przycinane na granicach znaków UTF-8.
- Dokładnie rejestruje zakresy początkowe i końcowe wielopoziomowych załączników `multipart` w surowym strumieniu bajtów, bez buforowania treści załączników.
- Rygorystycznie blokuje zbyt długie pojedyncze nagłówki, przekroczenie całkowitego limitu bajtów nagłówków oraz zbyt głęboką zagnieżdżoność.
- Dekodowanie zakodowanych słów RFC 2047 bez wyrażeń regularnych, z obsługą Base64, Quoted-Printable i składania białych znaków między sąsiednimi słowami.
- Konstruktor komunikatów RFC 5322 zgodny ze standardem, blokujący wstrzykiwanie CRLF w nazwach i wartościach nagłówków.
- Bezużywkowa maszyna stanów do podwajania i deduplikacji kropek w SMTP RFC 5321, zwracająca dokładną liczbę zużytych bajtów.

## Przykład użycia

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Skonstruuj komunikat RFC 5322 zgodny ze standardem
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Podawaj dane strumieniowo do parsera w małych blokach
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Zdekoduj zakodowane słowa RFC 2047 niezależnie
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Wykonaj podwajanie i deduplikację kropek w SMTP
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

## Opis interfejsu

- `ParserCfg`: konfiguracja limitów parsowania strumieniowego, zawierająca `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` oraz `max_snippet_byte`
- `MimeParser`: maszyna stanów do parsowania strumieniowego, oferująca `new`, `feed` i `finish`
- `ParsedMail`: wynik parsowania, zawierający `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` oraz `attachment_li`
- `AttachmentMeta`: metadane załącznika, zawierające `part_idx`, `file_name`, `content_type`, `disposition`, `offset` oraz `len`
- `decode_rfc2047`: dekodowanie zakodowanych słów RFC 2047 bez wyrażeń regularnych, z bezpieczną konwersją między UTF-8, ASCII a ISO-8859-1
- `MailBuilder`: konstruktor komunikatów RFC 5322, obsługujący `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` oraz `finish`
- `DotStuffer`: maszyna stanów do podwajania kropek w SMTP, oferująca `new`, `push` i `finish`
- `DotUnstuffer`: maszyna stanów do deduplikacji kropek w SMTP, oferująca `new` i `push`, zwracająca `DotStep` wskazujący, czy operacja zakończona oraz liczbę zużytych bajtów
- `Error`: wyliczenie błędów obejmujące `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` oraz `InvalidDotStream`
