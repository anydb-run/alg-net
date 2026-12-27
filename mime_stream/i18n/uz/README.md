# mime_stream

Bir o'tishli oqimli RFC 5322 va MIME tahlilgichi, xabar konstruktori hamda SMTP nuqtalarni shaffof saqlaydigan holatlar mashinasi.

Xabarni qabul qilish, indekslash va yetkazib berish zanjiri uchun mo'ljallangan; nol regulyar ifodalar yordamida kodlangan so'zlarni dekodlash, ixtiyoriy bayt chegaralarida oqimli tahlil, ilovalarning asl ofsetlarini aniqlash, boshliqqa kiritishdan himoya va nuqtalarni ikkilash orqali takrorlardan xalos etish.

## Xususiyatlar

- Bir o'tishli oqimli cheklangan holatlar mashinasi ixtiyoriy bayt bo'laklarini oqim tarzida kiritishni qo'llab-quvvatlaydi, chiqish butun paketni tahlil qilish natijasiga mos chiqadi
- Konvert maydonlarini, sikl sonini va oddiy matnli xulosani ajratib oladi, xulosa UTF-8 belgi chegaralariga muvofiq xavfsiz kesiladi
- Ko'p darajali `multipart` ilovalarining asl bayt oqimidagi boshlanish va tugash oralig'ini aniq qayd etadi, ilova tanasini keshda saqlamaydi
- Haddan tashqari uzun boshliq satrlarini, boshliqlar umumiy bayt chegarasini va haddan tashqari chuqur ichma-ich qatlamlanishni qat'iy to'sib qo'yadi
- Nol regulyar ifodalar yordamida RFC 2047 kodlangan so'zlarni dekodlash, Base64, Quoted-Printable hamda yonma-yon so'zlardagi bo'shliqlarni yig'ishni qo'llab-quvvatlaydi
- Standardga muvofiq RFC 5322 xabar konstruktori, boshliq nomlari va qiymatlariga CRLF kiritishni to'sib qo'yadi
- Soverin ajratmaydigan SMTP RFC 5321 nuqtalarni ikkilash va takrorlardan xalos etish holatlar mashinasi, iste'mol qilingan baytlar sonini aniq qaytaradi

## Ishlatish namoyishi

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Standardga muvofiq RFC 5322 xabarini tuzish
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Kichik bo'laklar shaklida tahlilgichga oqim tarzida kiritish
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 kodlangan so'zlarini alohida dekodlash
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP nuqtalarni ikkilash va takrorlardan xalos etishni qaytarish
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

## Interfeyslar tavsifi

- `ParserCfg`: Oqimli tahlil chegaralari sozlamasi; `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` va `max_snippet_byte` ni o'z ichiga oladi
- `MimeParser`: Oqimli tahlil holatlar mashinasi; `new`, `feed` va `finish` metodlarini taqdim etadi
- `ParsedMail`: Tahlil natijasi; `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` va `attachment_li` ni o'z ichiga oladi
- `AttachmentMeta`: Ilova metama'lumotlari; `part_idx`, `file_name`, `content_type`, `disposition`, `offset` va `len` ni o'z ichiga oladi
- `decode_rfc2047`: RFC 2047 kodlangan so'zlarini nol regulyar ifodalar yordamida dekodlaydi; UTF-8, ASCII va ISO-8859-1 formatlarni xavfsiz o'zgartirishni qo'llab-quvvatlaydi
- `MailBuilder`: RFC 5322 xabar konstruktori; `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` va `finish` funksiyalarini qo'llab-quvvatlaydi
- `DotStuffer`: SMTP nuqtalarni ikkilash holatlar mashinasi; `new`, `push` va `finish` metodlarini taqdim etadi
- `DotUnstuffer`: SMTP nuqtalardan takrorlarni olib tashlash holatlar mashinasi; `new` va `push` metodlarini taqdim etadi, tugaganini va iste'mol qilingan baytlar sonini ko'rsatuvchi `DotStep` ni qaytaradi
- `Error`: Xatolar enumeratori; `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` va `InvalidDotStream` xatolarini qamrab oladi
