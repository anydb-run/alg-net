# mime_stream

একক-পাস স্ট্রিমিং RFC 5322 ও MIME পার্সার, মেসেজ কনস্ট্রাক্টর এবং SMTP ডট-ট্রান্সপারেন্সি স্টেট মেশিন।

ইমেল গ্রহণ, ইনডেক্সিং ও ডেলিভারি লিংকে নির্দেশিত; শূন্য রেগুলার এক্সপ্রেশনে এনকোডেড শব্দ ডিকোডিং, যেকোনো বাইট-সীমানায় স্ট্রিমিং পার্সিং, অ্যাটাচমেন্টের মূল অফসেট নির্ধারণ, হেডার ইনজেকশন প্রতিরোধ এবং ডট-দ্বিগুণকরণের ডুপ্লিকেট অপসারণ।

## বৈশিষ্ট্য

- একক-পাস স্ট্রিমিং ফাইনাইট-স্টেট মেশিন, যেকোনো বাইট-চাংকে ইনপুট সমর্থন করে, আউটপুট পুরো প্যাকেট পার্সিংয়ের সঙ্গে সামঞ্জস্যপূর্ণ
- এনভেলপ ফিল্ড, লুপ-কাউন্টার ও প্লেইন-টেক্সট সারসংক্ষেপ নিষ্কাশন করে, সারসংক্ষেপটি UTF-8 অক্ষর-সীমানায় নিরাপদে ছেদ করা হয়
- বহু-স্তরের `multipart` অ্যাটাচমেন্টের মূল বাইট স্ট্রিমে শুরু ও শেষের পরিসর নির্ভুলভাবে রেকর্ড করে, অ্যাটাচমেন্ট বডি ক্যাশ করে না
- অতিরিক্ত দীর্ঘ একক হেডার, মোট হেডার বাইটের সীমা অতিক্রম ও অতিরিক্ত গভীর নেস্টিং কঠোরভাবে বাধা দেয়
- শূন্য রেগুলার এক্সপ্রেশনে RFC 2047 এনকোডেড শব্দ ডিকোডিং; Base64, Quoted-Printable এবং পাশাপাশি শব্দের মধ্যকার স্পেস ফোল্ডিং সমর্থন করে
- মানসম্মত RFC 5322 মেসেজ কনস্ট্রাক্টর, হেডার নাম ও মানের মধ্যে CRLF ইনজেকশন বাধা দেয়
- শূন্য অ্যালোকেশনের SMTP RFC 5321 ডট-দ্বিগুণকরণ ও ডুপ্লিকেট-অপসারণ স্টেট মেশিন, নির্ভুলভাবে কনজ্যুম করা বাইটের সংখ্যা ফেরত দেয়

## ব্যবহারের উদাহরণ

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // মানসম্মত RFC 5322 মেসেজ তৈরি করুন
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // ছোট ছোট ব্লকে স্ট্রিম করে পার্সারে ইনপুট দিন
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 এনকোডেড শব্দ স্বতন্ত্রভাবে ডিকোড করুন
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP ডট-দ্বিগুণকরণ ও ডুপ্লিকেট-অপসারণের রাউন্ডট্রিপ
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

## ইন্টারফেস বিবরণ

- `ParserCfg`：স্ট্রিমিং পার্সিংয়ের সীমা-কনফিগারেশন; এর মধ্যে রয়েছে `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` এবং `max_snippet_byte`
- `MimeParser`：স্ট্রিমিং পার্সিং স্টেট মেশিন; `new`, `feed` এবং `finish` প্রদান করে
- `ParsedMail`: পার্স করা মেইলের ফলাফল, যার মধ্যে রয়েছে `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` এবং `attachment_li`
- `AttachmentMeta`: অ্যাটাচমেন্ট মেটাডেটা, যার মধ্যে রয়েছে `part_idx`, `file_name`, `content_type`, `disposition`, `offset` এবং `len`
- `decode_rfc2047`: শূন্য রেগেক্সে RFC 2047 এনকোডেড শব্দ ডিকোড করে, UTF-8, ASCII ও ISO-8859-1 নিরাপদ রূপান্তর সমর্থন করে
- `MailBuilder`: RFC 5322 মেসেজ বিল্ডার, `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` এবং `finish` সমর্থন করে
- `DotStuffer`: SMTP ডট-ডাবলিং স্টেট মেশিন, `new`, `push`, `finish` প্রদান করে
- `DotUnstuffer`: SMTP ডট-ডিডুপ্লিকেশন স্টেট মেশিন, `new`, `push` প্রদান করে, `DotStep` রিটার্ন করে যা নির্দেশ করে সমাপ্ত হয়েছে কি না এবং কতটি বাইট কনজুম করা হয়েছে
- `Error`: এরর এনাম, যার মধ্যে রয়েছে `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` এবং `InvalidDotStream`
