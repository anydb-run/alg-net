# mime_stream

ஒரே கட்டம் ஸ்ட்ரீம் செய்யும் RFC 5322 மற்றும் MIME பகுப்பாய்வி, செய்தி உருவாக்கி மற்றும் SMTP புள்ளி-வெளிப்படை நிலை இயந்திரம்.

மின்னஞ்சல் பெறுதல், குறியீடு மற்றும் வழங்கல் சங்கிலிகளுக்கு; ரெகுலர் எக்ஸ்பிரஷன்கள் இல்லாமல் குறியாக்கப்பட்ட சொற்களைப் பிரித்தல், எந்தப் பைட் எல்லையிலும் ஸ்ட்ரீம் பகுப்பாய்வு, இணைப்புகளின் அசல் ஆஃப்செட் கண்டறிதல், தலைப்பு உட்செலுத்தல் தடுப்பு மற்றும் புள்ளி-இரட்டிப்பாக்கி மீண்டும் வரிசைப்படுத்துதல்.

## அம்சங்கள்

- ஒரே கட்டம் ஸ்ட்ரீம் செய்யும் வரையறுக்கப்பட்ட நிலை இயந்திரம்; எந்தப் பைட் துண்டுகளாக உள்ளீடு செய்யலாம், வெளியீடு முழுப் பொதியைப் பகுப்பாய்வு செய்வதற்குச் சமமானது
- என்வெலப் புலங்களை, சுழற்சி எண்ணிக்கையை மற்றும் தூய உரைச் சுருக்கத்தைப் பிரித்தெடுத்தல்; சுருக்கம் UTF-8 எழுத்து எல்லைகளில் பாதுகாப்பாக வெட்டப்படும்
- பல்நிலை `multipart` இணைப்புகளின் அசல் பைட் ஸ்ட்ரீமில் உள்ள தொடக்க-முடிவு வரம்புகளைத் துல்லியமாகப் பதிவு செய்கிறது; இணைப்பு உள்ளடக்கத்தைக் கேஷ் செய்யாது
- அளவுக்கு மிகுந்த தனித் தலைப்புகள், மொத்த தலைப்பு பைட் வரம்பைத் தாண்டியது மற்றும் மிக ஆழமான உட்குவைப்புகளைக் கடுமையாகத் தடுக்கிறது
- ரெகுலர் எக்ஸ்பிரஷன்கள் இல்லாமல் RFC 2047 குறியாக்கப்பட்ட சொற்களைப் பிரித்தல்; Base64, Quoted-Printable மற்றும் அருகிலுள்ள சொற்களுக்கு இடையிலான வெளிப்பாடு ஒன்றிணைப்பை ஆதரிக்கிறது
- தரநிர்ணய RFC 5322 செய்தி உருவாக்கி; தலைப்புப் பெயர்களிலும் மதிப்புகளிலும் CRLF உட்செலுத்தல்களைத் தடுக்கிறது
- நினைவக ஒதுக்கீடு இல்லாத SMTP RFC 5321 புள்ளி-இரட்டிப்பாக்கல் மற்றும் மீண்டும் வரிசைப்படுத்தல் நிலை இயந்திரம்; பயன்படுத்தப்பட்ட பைட்டுகளின் எண்ணிக்கையைத் துல்லியமாகத் திருப்பித் தருகிறது

## பயன்பாட்டு விளக்கம்

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // தரநிர்ணய RFC 5322 செய்தியை உருவாக்குதல்
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // சிறிய துண்டுகளாக ஸ்ட்ரீம் செய்து பகுப்பாய்விக்கு உள்ளீடு செய்தல்
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 குறியாக்கப்பட்ட சொற்களைத் தனியாகப் பிரித்தல்
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP புள்ளி-இரட்டிப்பாக்கல் மற்றும் மீண்டும் வரிசைப்படுத்துதல்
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

## இடைமுக விளக்கம்

- `ParserCfg`: ஸ்ட்ரீம் பகுப்பாய்வு வரம்புகளுக்கான அமைப்பு; `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` மற்றும் `max_snippet_byte` ஆகியவற்றை உள்ளடக்குகிறது
- `MimeParser`: ஸ்ட்ரீம் பகுப்பாய்வு நிலை இயந்திரம்; `new`, `feed`, `finish` ஆகியவற்றை வழங்குகிறது
- `ParsedMail`: பகுப்பாய்வு முடிவு; `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` மற்றும் `attachment_li` ஆகியவற்றை உள்ளடக்குகிறது
- `AttachmentMeta`: இணைப்பு மெட்டாடேட்டா; `part_idx`, `file_name`, `content_type`, `disposition`, `offset` மற்றும் `len` ஆகியவற்றை உள்ளடக்குகிறது
- `decode_rfc2047`: ரெகுலர் எக்ஸ்பிரஷன்கள் இல்லாமல் RFC 2047 குறியாக்கப்பட்ட சொற்களைப் பிரித்தல்; UTF-8, ASCII மற்றும் ISO-8859-1 ஆகியவற்றுக்குப் பாதுகாப்பான மாற்றங்களை ஆதரிக்கிறது
- `MailBuilder`: RFC 5322 செய்தி உருவாக்கி; `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` மற்றும் `finish` ஆகியவற்றை ஆதரிக்கிறது
- `DotStuffer`: SMTP புள்ளி-இரட்டிப்பாக்கல் நிலை இயந்திரம்; `new`, `push`, `finish` ஆகியவற்றை வழங்குகிறது
- `DotUnstuffer`: SMTP புள்ளி-மீண்டும் வரிசைப்படுத்தல் நிலை இயந்திரம்; `new`, `push` ஆகியவற்றை வழங்கி, முடிந்ததா என்பதையும் பயன்படுத்தப்பட்ட பைட்டுகளின் எண்ணிக்கையையும் குறிக்கும் `DotStep`-ஐத் திருப்பித் தருகிறது
- `Error`: தவறு கணக்கீடு; `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` மற்றும் `InvalidDotStream` ஆகியவற்றை உள்ளடக்குகிறது
