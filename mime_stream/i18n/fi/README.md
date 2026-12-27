# mime_stream

Yhden läpäisyn virtapohjainen RFC 5322- ja MIME-tulkkija, viestinrakentaja sekä SMTP-pisteiden läpinäkyvä tilakone.

Sähköpostin vastaanotto-, indeksointi- ja toimitusketjua varten toteutettu ratkaisu, joka dekodaa koodatut sanat säännöllisten lausekkeiden ilman, tukee millä tahansa bittirajalla tapahtuvaa virtakäsittelyä, liitteiden alkuperäisen siirtymän paikantamista, otsikkoinjektioiden torjumista ja pisteiden kaksoistamisen poistamista.

## Ominaisuudet

- Yhden läpäisyn virtapohjainen äärellinen tilakone, joka tukee mielivaltaisen kokoisten bittilohkojen syöttämistä ja tuottaa tuloksen, joka vastaa kokonaisen paketin käsittelyä.
- Poimii kirjekuorikentät, kierrätysluvut ja pelkkää tekstiä sisältävän tiivistelmän, joka katkaistaan turvallisesti UTF-8-merkkirajojen kohdalla.
- Tallentaa tarkasti usean tason `multipart`-liitteiden alkamis- ja lopetusalueet alkuperäisessä bittivirrassa ilman liitteiden sisällön välimuistiin tallentamista.
- Estää tiukasti liian pitkät yksittäiset otsikkorivit, kokonaisotsikoiden bittirajan ylitykset ja liian syvät lomittumiset.
- RFC 2047 -koodattujen sanojen dekodointi säännöllisten lausekkeiden ilman, tukee Base64:a, Quoted-Printable:ta ja vierekkäisten sanojen välisten tyhjien merkkien yhteenlaskua.
- RFC 5322 -viestinrakentaja, joka estää CRLF-injektiot otsikkonimissä ja -arvoissa.
- Allokointeja välttävä SMTP:n RFC 5321 -pisteiden kaksoistamis- ja poistamistilakone, joka palauttaa tarkasti kulutettujen bittien määrän.

## Käyttöesimerkki

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Rakennetaan standardin mukainen RFC 5322 -viesti
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Syötetään viesti pieninä lohkoina virtatulkkijaan
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Dekoodataan erikseen RFC 2047 -koodatut sanat
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP-pisteiden kaksoistaminen ja poistaminen edestakaisin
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

## Rajapintaselite

- `ParserCfg`: Virtatulkkijan rajoitusten määritys, johon kuuluvat `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` ja `max_snippet_byte`.
- `MimeParser`: Virtatulkkijan tilakone, jolla ovat käytettävissä `new`, `feed` ja `finish`.
- `ParsedMail`: Tulostulos, johon kuuluvat `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` ja `attachment_li`.
- `AttachmentMeta`: Liitteen metatiedot, joihin kuuluvat `part_idx`, `file_name`, `content_type`, `disposition`, `offset` ja `len`.
- `decode_rfc2047`: RFC 2047 -koodattujen sanojen dekodointi säännöllisten lausekkeiden ilman, tukee UTF-8:n, ASCII:n ja ISO-8859-1:n turvallista muuntamista.
- `MailBuilder`: RFC 5322 -viestinrakentaja, joka tukee `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` ja `finish`.
- `DotStuffer`: SMTP-pisteiden kaksoistamistilakone, jolla ovat käytettävissä `new`, `push` ja `finish`.
- `DotUnstuffer`: SMTP-pisteiden poistamistilakone, jolla ovat käytettävissä `new` ja `push` ja joka palauttaa `DotStep`-arvon ilmoittaakseen, onko käsittely päättynyt, sekä kulutettujen bittien määrän.
- `Error`: Virheluettelo, johon kuuluvat `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` ja `InvalidDotStream`.
