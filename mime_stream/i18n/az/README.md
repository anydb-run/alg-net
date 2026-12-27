# mime_stream

Bir keçidli axın rejimində RFC 5322 və MIME parçalayıcı, mesaj qurucusu və SMTP nöqtələrinin şəffaf vəziyyət maşını.

Pozaların qəbulu, indekslənməsi və çatdırılması zənciri üçün nəzərdə tutulmuşdur; sıfır regular ifadə ilə kodlanmış sözlərin dekodlanması, istənilən bayt sərhədində axın rejimində parçalama, əlavələrin ilkin ofsetlərinin müəyyənləşdirilməsi, başlıq enjeksiyonundan qorunma və nöqtələrin ikiqatlaşdırılması yolu ilə təkrarlanmaların aradan qaldırılmasını həyata keçirir.

## Xüsusiyyətlər

- Bir keçidli axın rejimində sonlu vəziyyət maşını; istənilən bayt blokunun verilməsini dəstəkləyir, çıxış tam paketin parçalanması ilə eynidir
- Zarf sahələrini, dövr sayısını və sadə mətn xülasəsini çıxarır; xülasə UTF-8 simvol sərhədləri üzrə təhlükəsiz kəsilir
- Çoxsəviyyəli `multipart` əlavələrinin ilkin bayt axınındakı başlanğıc və sonluq aralıqlarını dəqiq qeyd edir, əlavə mətnini əzbərdə saxlamır
- Çox uzun tək başlıqları, başlıqların ümumi bayt limitini və həddindən artıq dərin qəlpələri ciddi şəkildə bloklayır
- Sıfır regular ifadə ilə RFC 2047 kodlanmış sözlərinin dekodlanması; Base64, Quoted-Printable və bitişik sözlərin boşluqlarla birləşdirilməsini dəstəkləyir
- Standart RFC 5322 mesaj qurucusu; başlıq adları və dəyərlərində CRLF enjeksiyonlarını bloklayır
- Sıfır ayırma SMTP RFC 5321 nöqtələrinin ikiqatlaşdırılması və təkrarlanmaların aradan qaldırılması vəziyyət maşını; sərf edilmiş baytların sayını dəqiq qaytarır

## İstifadə nümunəsi

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Standart RFC 5322 mesajı qurun
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Parçalayıcıya kiçik bloklar şəklində axınla verin
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 kodlanmış sözlərini ayrıca dekod edin
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP nöqtələrinin ikiqatlaşdırılması və təkrarlanmaların aradan qaldırılması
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

## Arayüz izahı

- `ParserCfg`: Axınla parçalama limitlərinin konfiqurasiyası; `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` və `max_snippet_byte` sahələrini ehtiva edir
- `MimeParser`: Axınla parçalama vəziyyət maşını; `new`, `feed` və `finish` metodlarını təqdim edir
- `ParsedMail`: Parçalama nəticəsi; `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` və `attachment_li` sahələrini ehtiva edir
- `AttachmentMeta`: Əlavə metadatası; `part_idx`, `file_name`, `content_type`, `disposition`, `offset` və `len` sahələrini ehtiva edir
- `decode_rfc2047`: RFC 2047 kodlanmış sözlərini sıfır regular ifadə ilə dekod edir; UTF-8, ASCII və ISO-8859-1 arasında təhlükəsiz çevirməni dəstəkləyir
- `MailBuilder`: RFC 5322 mesaj qurucusu; `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` və `finish` sahələrini dəstəkləyir
- `DotStuffer`: SMTP nöqtələrinin ikiqatlaşdırılması vəziyyət maşını; `new`, `push` və `finish` metodlarını təqdim edir
- `DotUnstuffer`: SMTP nöqtələrinin təkrarlanmalarının aradan qaldırılması vəziyyət maşını; `new` və `push` metodlarını təqdim edir, `DotStep` qaytararaq prosesin bitib-bitmədiyini və sərf edilmiş baytların sayını bildirir
- `Error`: Səhv enumu; `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` və `InvalidDotStream` hallarını əhatə edir
