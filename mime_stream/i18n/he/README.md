# mime_stream

מנתח, בונה ומכונת מצבים שקופה לנקודות עבור RFC 5322 ו-MIME, במעבר אחד ובזרימה.

מותאם למסלול קבלת דואר, אינדוקס ומסירה; ללא ביטויים רגולריים, מפענח מילים מקודדות, מנתח זרימות בכל גבול בייט, מציב מיקומים של קבצים מצורפים, מגן נגד הזרקת ראשים ומסיר כפילויות באמצעות הכפלת נקודות.

## תכונות

- מכונת מצבים סופית בזרימה במעבר אחד, תומכת בהזנת נתחים בגודל שרירותי, והפלט זהה לניתוח חבילה שלמה
- מפיק שדות מעטפה, ספירת לולאות ותקציר טקסט רגיל; התקציר נחתך בבטחה לפי גבולות התווים של UTF-8
- רושם במדויק את טווחי ההתחלה והסיום של קבצים מצורפים מרובי רמות מסוג `multipart` בזרימת הבייטים המקורית, ללא אחסון תוכן הקבצים במטמון
- חוסם בחומרה ראשים יחידים ארוכים מדי, סך כולל של ראשים עולה על הגבול, ועיגום עמוק מדי
- פיענוח מילים מקודדות לפי RFC 2047 ללא ביטויים רגולריים, תומך ב-Base64, Quoted-Printable ובדחיסת רווחים בין מילים סמוכות
- בונה הודעות תקני RFC 5322, חוסם הזרקת CRLF בשמות הראשים ובתוכניהם
- מכונת מצבים ללא הקצאות להכפלת נקודות ולסילוק כפילויות ב-SMTP לפי RFC 5321, מחזירה במדויק את מספר הבתים שנצרכו

## הדגמת שימוש

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // בניית הודעה תקנית לפי RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // הזנת נתחים קטנים בזרימה למנתח
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // פיענוח נפרד של מילים מקודדות לפי RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // הכפלת נקודות וסילוק כפילויות ב-SMTP והחזרה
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

## תיאור ממשקים

- `ParserCfg`: הגדרות מגבלות לניתוח בזרימה, הכוללות `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` ו-`max_snippet_byte`
- `MimeParser`: מכונת מצבים לניתוח בזרימה, מספקת `new`, `feed` ו-`finish`
- `ParsedMail`: תוצאות הניתוח, הכוללות `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` ו-`attachment_li`
- `AttachmentMeta`: מטא-נתוני קובץ מצורף, הכוללים `part_idx`, `file_name`, `content_type`, `disposition`, `offset` ו-`len`
- `decode_rfc2047`: פיענוח מילים מקודדות לפי RFC 2047 ללא ביטויים רגולריים, תומך בהמרה בטוחה בין UTF-8, ASCII ו-ISO-8859-1
- `MailBuilder`: בונה הודעות RFC 5322, תומך ב-`from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` ו-`finish`
- `DotStuffer`: מכונת מצבים להכפלת נקודות ב-SMTP, מספקת `new`, `push` ו-`finish`
- `DotUnstuffer`: מכונת מצבים לסילוק כפילויות נקודות ב-SMTP, מספקת `new` ו-`push`, מחזירה `DotStep` המציין אם הסתיים התהליך ואת מספר הבתים שנצרכו
- `Error`: פנתאון שגיאות, הכולל `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` ו־`InvalidDotStream`
