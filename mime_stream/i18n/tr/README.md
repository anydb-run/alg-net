# mime_stream

Tek geçişli akışkan RFC 5322 ve MIME ayrıştırıcı, ileti oluşturucu ve SMTP nokta saydam durum makinesi.

E-posta kabul, indeksleme ve dağıtım hattı için; sıfır regex ile kodlanmış sözcük çözmesi, serbest bayt sınırı akışkan ayrıştırma, eklenti ham ofset konumlandırma, başlık enjeksiyonu koruması ve nokta ikizleme giderme.

## Özellikler

- Tek geçişli akışkan sonlu durum makinesi, serbest bayt blok beslemeyi destekler; çıktı, tüm iletinin ayrıştırılmasıyla tutarlıdır.
- Zarf alanlarını, döngü sayacını ve düz metin özetini çeker; özet, UTF-8 karakter sınırında güvenle kesilir.
- Çok düzeyli `multipart` eklentilerin ham bayt akışındaki başlangıç ve bitiş aralıklarını hassas biçimde kaydeder; eklenti gövdesini önbelleğe almaz.
- Aşırı uzun tek başlık, toplam başlık bayt sınırı aşımı ve aşırı derin iç içe geçme durumlarını kesin olarak engeller.
- Sıfır regex RFC 2047 kodlanmış sözcük çözmesi; Base64, Quoted-Printable ve komşu sözcüklerde boşluk kısaltma destekler.
- Uygun RFC 5322 ileti oluşturucu; başlık adı ve başlık değeri içindeki CRLF enjeksiyonunu engeller.
- Sıfır ayırma SMTP RFC 5321 nokta ikizleme ve giderme durum makinesi; tüketilen bayt sayısını hassas olarak döndürür.

## Kullanım Örneği

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Uygun RFC 5322 iletisi oluşturur
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Ayrıştırıcıya küçük bloklar halinde akışkan besler
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 kodlanmış sözcüğü bağımsız olarak çözer
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP nokta ikizleme ve giderme gidiş-dönüş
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

## Arayüz Açıklaması

- `ParserCfg`: Akışkan ayrıştırma sınırı yapılandırması; `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` ve `max_snippet_byte` içerir.
- `MimeParser`: Akışkan ayrıştırma durum makinesi; `new`, `feed`, `finish` sağlar.
- `ParsedMail`: Ayrıştırma sonucu; `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` ve `attachment_li` içerir.
- `AttachmentMeta`: Eklenti meta verisi; `part_idx`, `file_name`, `content_type`, `disposition`, `offset` ve `len` içerir.
- `decode_rfc2047`: Sıfır regex RFC 2047 kodlanmış sözcük çözmesi; UTF-8, ASCII ve ISO-8859-1 güvenli dönüşümünü destekler.
- `MailBuilder`: RFC 5322 ileti oluşturucu; `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` ve `finish` destekler.
- `DotStuffer`: SMTP nokta ikizleme durum makinesi; `new`, `push`, `finish` sağlar.
- `DotUnstuffer`: SMTP nokta giderme durum makinesi; `new`, `push` sağlar, `DotStep` döndürerek sona erip ermediğini ve tüketilen bayt sayısını belirtir.
- `Error`: Hata sayımı; `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` ve `InvalidDotStream` kapsar.
