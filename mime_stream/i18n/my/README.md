# mime_stream

တစ်ကြိမ်တည်း စီးဆင်းဖတ်ရှုသည့် RFC 5322 နှင့် MIME ဖတ်ရှုသည့်စက်၊ မက်ဆေ့ချ်တည်ဆောက်သည့်စက်နှင့် SMTP အမှတ်ပြောင်း မထွင်သော အခြေအနေစက်။

အီးမေးလ် လက်ခံခြင်း၊ အညွှန်းတပ်ခြင်းနှင့် ပို့ဆောင်ခြင်း လမ်းကြောင်းအတွက် ရည်ရွယ်ပြီး၊ regular expression မသုံးဘဲ စာရိုက်ကုဒ်စကားလုံး ဖတ်ရှင်းခြင်း၊ မည်သည့် byte အဆက်မဆို စီးဆင်းဖတ်ရှုခြင်း၊ attached file ၏ မူလ offset နေရာရှာဖွေခြင်း၊ header ထည့်သွင်းမှု ကာကွယ်ခြင်းနှင့် အမှတ်နှစ်ထပ်ပြု၍ ထပ်တလဲလဲမှု ဖယ်ရှားခြင်းတို့ကို အကောင်အထည်ဖော်သည်။

## လက်စွမ်းဆောင်ရည်များ

- တစ်ကြိမ်တည်း စီးဆင်းဖတ်ရှုသည့် အခြေအနေကန့်သတ်ထားသောစက်ဖြစ်ပြီး၊ မည်သည့် byte အစိတ်အပိုင်းဖြင့်မဆို ထည့်သွင်းနိုင်ကာ ထုတ်လုပ်ချက်သည် package တစ်ခုလုံး ဖတ်ရှုခြင်းနှင့် ကိုက်ညီသည်
- envelope field များ၊ received header အရေအတွက်နှင့် plain text အနှစ်ချုပ်တို့ကို ထုတ်ယူပြီး၊ အနှစ်ချုပ်ကို UTF-8 character boundary အတိုင်း အန္တရာယ်ကင်းစွာ ဖြတ်တောက်သည်
- မျက်နှာပြင်အဆင့်များစွာပါသော `multipart` attached file များ၏ မူလ byte stream အတွင်း စတင်နေရာနှင့် ပြီးဆုံးနေရာကို အတိအကျ မှတ်တမ်းတင်ပြီး၊ attached file body ကို cache မလုပ်ပါ
- အလွန်ရှည်လျားသော header တစ်ကြောင်း၊ header စုစုပေါင်း byte အမြင့်ဆုံးကန့်သတ်ချက်နှင့် အလွန်နက်ရှိုင်းသော nested structure များကို တင်းကျပ်စွာ ဟန့်တားသည်
- regular expression မသုံးဘဲ RFC 2047 စာရိုက်ကုဒ်စကားလုံး ဖတ်ရှင်းခြင်း၊ Base64၊ Quoted-Printable နှင့် အနီးရှိစကားလုံးများကို whitespace ဖြင့် ပေါင်းစပ်ခြင်းတို့ကို ပံ့ပိုးသည်
- စံနှုန်းတကျ RFC 5322 မက်ဆေ့ချ်တည်ဆောက်သည့်စက်ဖြစ်ပြီး၊ header name နှင့် header value အတွင်း CRLF ထည့်သွင်းမှုများကို ဟန့်တားသည်
- memory allocation လုံးဝမလုပ်ဘဲ SMTP RFC 5321 အမှတ်နှစ်ထပ်ပြုခြင်းနှင့် ထပ်တလဲလဲမှုဖယ်ရှားခြင်း အခြေအနေစက်ဖြစ်ပြီး၊ စားသုံးပြီးသား byte အရေအတွက်ကို အတိအကျ ပြန်ပေးသည်

## အသုံးပြုပုံပြသချက်

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // စံနှုန်းတကျ RFC 5322 မက်ဆေ့ခ််တစ်ခုကို တည်ဆောက်ခြင်း
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // အစိတ်အပိုင်းငယ်များအဖြစ် စီးဆင်းဖတ်ရှုသည့်စက်ထဲသို့ ထည့်သွင်းခြင်း
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 စာရိုက်ကုဒ်စကားလုံးများကို သီးခြားဖြေရှင်းခြင်း
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP အမှတ်နှစ်ထပ်ပြုခြင်းနှင့် ထပ်တလဲလဲမှုဖယ်ရှားခြင်း အပြန်အလှန်လုပ်ဆောင်ခြင်း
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

## interface ရှင်းလင်းချက်

- `ParserCfg`：စီးဆင်းဖတ်ရှုမှု၏ အမြင့်ဆုံးကန့်သတ်ချက်ဆိုင်ရာ configuration ဖြစ်ပြီး၊ `max_header_line_byte`၊ `max_header_total_byte`၊ `max_nest_depth` နှင့် `max_snippet_byte` တို့ ပါဝင်သည်
- `MimeParser`：စီးဆင်းမှု ခွဲခြမ်းစိတ်ဖြာမှု စတိတ်မက်ချင်၊ `new`၊ `feed`၊ `finish` တို့ကို ပံ့ပိုးပေးသည်
- `ParsedMail`：ခွဲခြမ်းစိတ်ဖြာမှု ရလဒ်၊ `from`၊ `to_li`၊ `cc_li`၊ `subject`၊ `date`၊ `message_id`၊ `in_reply_to`၊ `auto_submitted`၊ `received_cnt`၊ `snippet` နှင့် `attachment_li` တို့ ပါဝင်သည်
- `AttachmentMeta`：ပူးတွဲဖိုင် မက်တာဒေတာ၊ `part_idx`၊ `file_name`၊ `content_type`၊ `disposition`၊ `offset` နှင့် `len` တို့ ပါဝင်သည်
- `decode_rfc2047`：Regex မသုံးဘဲ RFC 2047 encoded words များကို ဖြေရှင်းပေးသည်၊ UTF-8၊ ASCII နှင့် ISO-8859-1 အကြား ဘေးကင်းသော ပြောင်းလဲမှုကို ပံ့ပိုးသည်
- `MailBuilder`：RFC 5322 မှတ်တမ်း တည်ဆောက်ကိရိယာ၊ `from`၊ `to`၊ `cc`၊ `subject`၊ `date`၊ `message_id`၊ `reply_to`၊ `references`၊ `received`၊ `header`၊ `body_text` နှင့် `finish` တို့ကို ပံ့ပိုးသည်
- `DotStuffer`：SMTP dot-stuffing စတိတ်မက်ချင်၊ `new`၊ `push`၊ `finish` တို့ကို ပံ့ပိုးပေးသည်
- `DotUnstuffer`：SMTP dot-unstuffing စတိတ်မက်ချင်၊ `new`၊ `push` တို့ကို ပံ့ပိုးပေးပြီး `DotStep` ကို ပြန်ပေးသည်၊ ပြီးဆုံးခြင်းနှင့် သုံးစွဲပြီးသော ဘိုက်အရေအတွက်ကို ဖော်ပြသည်
- `Error`：အမှား enum၊ `HeaderTooLarge`၊ `HeaderLineTooLong`၊ `MaxNestDepth`၊ `CrlfInjection`၊ `MalformedHeader`၊ `MalformedMime` နှင့် `InvalidDotStream` တို့ ပါဝင်သည်
