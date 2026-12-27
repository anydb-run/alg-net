# mime_stream

አንድ-ጊዜ ስትሪሚንግ RFC 5322 እና MIME ተንተ�

ከኢሜይል መቀባይ፣ አሃዝ ማዕቀፍ ከ ማሳጫ ስሪት ጋር በተዛመደ፣ ዜሮ ሬጌክስ ብቻ የሆነ የኮድ-ምዝገባ መፍታት፣ በማንኛውም ባይት ገደብ የፈሳሽ ትንተና፣ የገለባባ መሰረታዊ ኦፊስ ማግኛ፣ የራስ ገባት ጋራክታ መጠበቅ ከ ድነት-ቀጣይ ድግግሞሽ ማስወገድ ጋር።

## ባህሪያት

- ትንሹ-ሳምንት የፈሳሽ ገደብ-ላካዊ ሁነታ ሜሺን፣ በማንኛውም ባይት ጥቅል ማስገባት ይደግፋል፣ ፈጸማ ከሙሉ-ጥቅል ትንተና ጋር እርግጭኑ ይሆናል
- የክበት መስኮችን፣ የግዕዝ ገምጋሚዎችን ከ ንጹህ ጽሑፍ ማጠቃለያ ጋር ይቀጥራል፤ ማጠቃለያው በ UTF-8 ንብ-ገደብ በአስርት ይፈጸማል
- ወቅታዊ-ሁለት የ `multipart` ገለባባዎችን በመሰረታዊ ባይት ፈሳሽ ውስጥ ያሉ ጀምር-ዚጋ ገደቦችን በትክክል ይመዝግባል፣ የገለባባ ማዕከል አይጠብቅም
- በጣም ረጅም ራስ፣ በጣም ረጅም ጠቅላላ ራስ ባይት ገደብ ከ በጣም ጥልቅ ውስጥ-አቅጣጭ ጋር በጥብቅ ይገታ
- ዜሮ ሬጌክስ RFC 2047 ኮድ-ምዝገባ መፍታት፣ Base64፣ Quoted-Printable ከ አቀራራቢ ስም-ፍሳፈስ ማጠቃፋት ይደግፋል
- ደህንነቱ የተጠበቀ RFC 5322 መልዕክት አቀዳዳ፣ በራስ ስም ከ ራስ ሥፋት ውስጥ ያለ CRLF ገባትን ይገታ
- ዜሮ-አቅጣጫ SMTP RFC 5321 ድነት-ቀጣይ ከ ድነት-ድግግሞሽ ሁነታ ሜሺን፣ በትክክል ተጠቃሟቸው ባይት ቁጥር ይመልሳል

## መጠቀም ማሳያ

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // ደህንነቱ የተጠበቀ RFC 5322 መልዕክት ይገነባል
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // በትንሹ-ጥቅል ከፈሳሽ ሁኔታ ወደ ትንታኞታዊ ያስገባል
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // ተጣራጭ RFC 2047 ኮድ-ምዝገባ ይፈታል
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP ድነት-ቀጣይ ከ ድነት-ድግግሞሽ ሙሉ ዙር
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

## ኢንተርፌስ ማብራሪያ

- `ParserCfg`፡ የፈሳሽ ትንተና ገደብ አወቀቀ፣ `max_header_line_byte`፣ `max_header_total_byte`፣ `max_nest_depth` ከ `max_snippet_byte`ን ይጠቀማል
- `MimeParser`፡ የፈሳሽ ትንተና ሁነታ ሜሺን፣ `new`፣ `feed`፣ `finish` ያቀርባል
- `ParsedMail`፡ የትንተና ውጤት፣ `from`፣ `to_li`፣ `cc_li`፣ `subject`፣ `date`፣ `message_id`፣ `in_reply_to`፣ `auto_submitted`፣ `received_cnt`፣ `snippet` ከ `attachment_li`ን ይጠቀማል
- `AttachmentMeta`፡ የገለባባ ሜታ-ዳታ፣ `part_idx`፣ `file_name`፣ `content_type`፣ `disposition`፣ `offset` ከ `len`ን ይጠቀማል
- `decode_rfc2047`፡ ዜሮ ሬጌክስ RFC 2047 ኮድ-ምዝገባ መፍታት፣ UTF-8፣ ASCII ከ ISO-8859-1 ደህንነታዊ መቀየሪያ ይደግፋል
- `MailBuilder`፡ RFC 5322 መልዕክት አቀዳዳ፣ `from`፣ `to`፣ `cc`፣ `subject`፣ `date`፣ `message_id`፣ `reply_to`፣ `references`፣ `received`፣ `header`፣ `body_text` ከ `finish`ን ይደግፋል
- `DotStuffer`፡ SMTP ድነት-ቀጣይ ሁነታ ሜሺን፣ `new`፣ `push`፣ `finish` ያቀርባል
- `DotUnstuffer`፡ SMTP ድነት-ድግግሞሽ ሁነታ ሜሺን፣ `new`፣ `push` ያቀርባል፣ `DotStep` ይመልሳል ስለመጨረሻው እና የተጠቀሙ ባይት ቁጥር ያሳያል
- `Error`፡ ስህተት አባላት፣ `HeaderTooLarge`፣ `HeaderLineTooLong`፣ `MaxNestDepth`፣ `CrlfInjection`፣ `MalformedHeader`፣ `MalformedMime` ከ `InvalidDotStream`ን ይጠቅላል
