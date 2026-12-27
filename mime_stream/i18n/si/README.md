# mime_stream

එක් සංචාරයකින් ප්‍රවාහාත්මකව RFC 5322 සහ MIME විශ්ලේෂණය කරන, පණිව

ඊමේල් පිළිගැනීම, දර්ශක සකස් කිරීම සහ භාරදීමේ දාමය සඳහා, ශුන්‍ය රෙගුලර් එක්ස්ප්‍රෙෂන් භාවිතයෙන් කේතිත වචන විසංකේතනය කිරීම, ඕනෑම බයිට් සීමාවකින් ප්‍රවාහාත්මක විශ්ලේෂණය කිරීම, අනුබද්ධගතවල මූලික ඉස්ථාන නිර්ණය කිරීම, හෙඩර් ඇතුළු කිරීමේ ආරක්ෂාව සහ කොටු ද්විගුණීකරණයෙන් ද්විත්ව ඉවත් කිරීම සපයයි.

## විශේෂාංග

- එක් සංචාරයකින් ක්‍රියා කරන සීමිත-තත්ත්ව යන්ත්‍රයක් වන අතර, ඕනෑම බයිට් කොටසකින් ප්‍රවාහාත්මකව ආදානය කිරීමට සහාය වේ; එහි නිසාරණය සම්පූර්ණ පැකට් විශ්ලේෂණයට සමාන වේ.
- ඇමුණුම් ක්ෂේත්‍ර, පුනරාවර්තන ගණනය සහ පිරිසිදු පෙළ සාරාංශය නිසාරණය කරයි; සාරාංශය UTF-8 අක්ෂර සීමාවන් අනුව ආරක්ෂිතව කපා දමයි.
- `multipart` අනුබද්ධගතවල බහු මට්ටම්වල මූලික බයිට් ප්‍රවාහය තුළ ඇරඹුම් සහ අවසාන පරාස නිශ්චිතව සටහන් කරයි; අනුබද්ධගතවල ප්‍රධාන අන්තර්ගතය කැෂ් නොකරයි.
- අධික දිගැති තනි හෙඩර්, හෙඩර් සමස්ත බයිට් සීමාව ඉක්මවීම සහ අධික ගැඹුරින් ඇතුළත් වූ නෙස්ට් කිරීම් දැඩිව අවහිර කරයි.
- ශුන්‍ය රෙගුලර් එක්ස්ප්‍රෙෂන් භාවිතයෙන් RFC 2047 කේතිත වචන විසංකේතනය කරයි; Base64, Quoted-Printable සහ අසල්වැසි වචනවල හිස්බිම් සංයෝජනයට සහාය වේ.
- RFC 5322 පණිවිඩ ගොඩනඟන්නා ප්‍රමිතිගත කරයි; හෙඩර් නාම සහ හෙඩර් අගයන් තුළ CRLF ඇතුළු කිරීම් අවහිර කරයි.
- ශුන්‍ය-අයවැය SMTP RFC 5321 කොටු ද්විගුණීකරණ සහ ද්විත්ව ඉවත් කිරීමේ තත්ත්ව යන්ත්‍රයක් වන අතර, පරිභෝජනය කළ බයිට් සංඛ්‍යාව නිශ්චිතව ආපසු ලබා දෙයි.

## භාවිත නිදර්ශනය

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // ප්‍රමිතිගත RFC 5322 පණිවිඩයක් ගොඩනඟන්න
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // කුඩා කොටස් ලෙස ප්‍රවාහාත්මකව විශ්ලේෂකයට ආදානය කරන්න
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 කේතිත වචන ස්වාධීනව විසංකේතනය කරන්න
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP කොටු ද්විගුණීකරණය සහ ද්විත්ව ඉවත් කිරීමේ ආපසු යාම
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

## අතුරුමුහුණත් විස්තර

- `ParserCfg`: ප්‍රවාහාත්මක විශ්ලේෂණයේ උපරිම සීමා සැකසුම්; `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` සහ `max_snippet_byte` ඇතුළත් වේ.
- `MimeParser`: ප්‍රවාහාත්මක විශ්ලේෂණ තත්ත්ව යන්ත්‍රය; `new`, `feed` සහ `finish` සපයයි.
- `ParsedMail`: විශ්ලේෂණ ප්‍රතිඵලය; `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` සහ `attachment_li` ඇතුළත් වේ.
- `AttachmentMeta`: අනුබද්ධගතවල මෙටාදතා; `part_idx`, `file_name`, `content_type`, `disposition`, `offset` සහ `len` ඇතුළත් වේ.
- `decode_rfc2047`: ශුන්‍ය රෙගුලර් එක්ස්ප්‍රෙෂන් භාවිතයෙන් RFC 2047 කේතිත වචන විසංකේතනය කරයි; UTF-8, ASCII සහ ISO-8859-1 ආරක්ෂිත පරිවර්තනයට සහාය වේ.
- `MailBuilder`: RFC 5322 පණිවිඩ ගොඩනඟන්නා; `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` සහ `finish` සඳහා සහාය වේ.
- `DotStuffer`: SMTP කොටු ද්විගුණීකරණ තත්ත්ව යන්ත්‍රය; `new`, `push` සහ `finish` සපයයි.
- `DotUnstuffer`: SMTP කොටු ද්විත්ව ඉවත් කිරීමේ තත්ත්ව යන්ත්‍රය; `new` සහ `push` සපයන අතර, අවසන් වී ඇත්ද යන්න සහ පරිභෝජනය කළ බයිට් සංඛ්‍යාව දක්වන `DotStep` ආපසු ලබා දෙයි.
- `Error`: දෝෂ නාමාවලිය; `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` සහ `InvalidDotStream` ඇතුළත් වේ.
