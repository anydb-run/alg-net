# mime_stream

Vieno praejimo srautinis RFC 5322 ir MIME analizatorius, pranešimų konstruktorius ir SMTP taškų skaidrumo būsenos mašina。

Skirtas el. laiškų priėmimo, indeksavimo ir pristatymo grandinei: be reguliariųjų išraiškų atkoduojami koduoti žodžiai, atliekamas srautinis analizavimas bet kuriomis baitų ribomis, nustatomos priedų pradinės posūkio vietos, užtikrinama apsauga nuo antraščių įterpimo ir taškų dubliavimo pašalinimas。

## Savybės

- Vieno praejimo srautinė baigtinių būsenų mašina, palaikanti bet kokio dydžio baitų gabalų pateikimą; išėjimas atitinka viso paketo analizę
- Išskiriami vokelio laukai, ciklių skaitikliai ir paprasto teksto santrauka; santrauka saugiai apkarpyta pagal UTF-8 simbolių ribas
- Tiksliai registruojami kiekvieno lygio `multipart` priedų pradžios ir pabaigos intervalai originaliajame baitų sraute; priedų turinys nekaunomas
- Griežtai blokuojama pernelyg ilga atskira antraštė, bendras antraščių baitų limitas ir pernelyg gili įdėtis
- Be reguliariųjų išraiškų atkoduojami RFC 2047 koduoti žodžiai, palaikomi Base64, Quoted-Printable ir gretimų žodžių tarpų sujungimas
- Standartizuotas RFC 5322 pranešimų konstruktorius, blokuojantis CRLF įterpimą antraščių pavadinimuose ir reikšmėse
- Be atminties skyrimo veikianti SMTP RFC 5321 taškų dubliavimo ir pašalinimo būsenos mašina, tiksliai grąžinanti suvartotų baitų skaičių

## Naudojimo pavyzdys

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Sukurkite standartizuotą RFC 5322 pranešimą
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Srautiškai pateikite analiziatoriui mažais gabalais
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Atskirai atkoduokite RFC 2047 koduotus žodžius
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP taškų dubliavimo ir pašalinimo ciklas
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

## Sąsajų aprašymas

- `ParserCfg`: srautinės analizės apribojimų konfigūracija, apimanti `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` ir `max_snippet_byte`
- `MimeParser`: srautinės analizės būsenos mašina, teikianti `new`, `feed` ir `finish`
- `ParsedMail`: analizės rezultatas, apimantis `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` ir `attachment_li`
- `AttachmentMeta`：priedo metaduomenys, apimantys `part_idx`, `file_name`, `content_type`, `disposition`, `offset` ir `len`
- `decode_rfc2047`：dekodavimas be reguliariųjų išraiškų RFC 2047 koduotiems žodžiams, saugus konvertavimas į UTF-8, ASCII ir ISO-8859-1
- `MailBuilder`：RFC 5322 pranešimo konstruktoriaus, palaikantis `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` ir `finish`
- `DotStuffer`：SMTP taškų dubliavimo būsenos automatas, teikiantis `new`, `push` ir `finish`
- `DotUnstuffer`：SMTP taškų pertekliaus šalinimo būsenos automatas, teikiantis `new` ir `push`, grąžinantis `DotStep`, nurodantį, ar srautas baigtas, ir suvartotų baitų skaičių
- `Error`：klaidų sąvardija, apimanti `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` ir `InvalidDotStream`
