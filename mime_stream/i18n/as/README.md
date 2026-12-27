# mime_stream

এক-পাল্লীয়া প্ৰবাহীয় RFC 5322 আৰু MIME বিশ্লেষক, মেছেজ নিৰ্মাতা আৰু SMTP ড'ট-স্বচ্ছ অৱস্থা-যন্ত্ৰ।

ই-মেইল গ্ৰহণ, ইণ্ডেক্সিং আৰু ডেলিভাৰী সংযোগৰ বাবে; শূন্য-ৰেগেক্সে এনক'ডেড-ৱৰ্ড ডিক'ডিং, যিকোনো বাইট-সীমা প্ৰবাহীয় বিশ্লেষণ, সংযুক্তৰ কাঁচা অফচেট চিনাক্তকৰণ, হেডাৰ ইনজেকশনৰ সন্মুখীনতা আৰু ড'ট-ষ্টাফিং ডি-ডুপ্লিকেচন।

## বৈশিষ্ট্য

- এক-পাল্লীয়া প্ৰবাহীয় সীমিত অৱস্থা-যন্ত্ৰ, যিকোনো বাইট-চাংক দিয়াৰ সুবিধা আছে, আৰু ফলাফল সম্পূৰ্ণ মেছেজ বিশ্লেষণৰ সৈতে একে
- এনভেৰ'পেল ফিল্ড, লুপ ৰেখাংশ আৰু প্লেইন-টেক্সট স্নিপেট নিষ্কাষণ, স্নিপেট UTF-8 অক্ষৰ-সীমাৰ ওচৰত নিৰাপদভাৱে কাটা হৈছে
- বহু-স্তৰ `multipart` সংযুক্তৰ কাঁচা বাইট-স্ৰোতত আৰম্ভ-শেষ অন্তৰাল নিৰ্ভুলভাৱে চিনাক্ত কৰা হয়, সংযুক্তৰ মূল সংৰেখা কেশ নোহয়
- অতি-দীৰ্ঘ একক হেডাৰ, মুঠ হেডাৰ বাইটৰ সৰ্বোচ্চ সীমা আৰু অতি-গভীৰ নেষ্টিং সৰ্কমে ৰোধ কৰা হয়
- শূন্য-ৰেগেক্স RFC 2047 এনক'ডেড-ৱৰ্ড ডিক'ডিং, Base64, Quoted-Printable আৰু কাষৰীয়া ৱৰ্ডৰ ফাঁক-ফুঁক মেলাৰ সুবিধা আছে
- প্ৰমাণিক RFC 5322 মেছেজ নিৰ্মাতা, হেডাৰ নাম আৰু হেডাৰ মানত CRLF ইনজেকশন ৰোধ কৰা হয়
- শূন্য-আল'কেচন SMTP RFC 5321 ড'ট-ষ্টাফিং আৰু ডি-ডুপ্লিকেচন অৱস্থা-যন্ত্ৰ, খৰচ কৰা বাইটৰ সংখ্যা নিৰ্ভুলভাৱে ঘূৰাই দিয়ে

## ব্যৱহাৰৰ দৃষ্টান্ত

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // প্ৰমাণিক RFC 5322 মেছেজ সৃষ্টি কৰক
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // সৰু চাংকত প্ৰবাহীয়ভাৱে বিশ্লেষকলৈ দিয়ক
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 এনক'ডেড-ৱৰ্ড স্বতন্ত্ৰভাৱে ডিক'ড কৰক
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP ড'ট-ষ্টাফিং আৰু ডি-ডুপ্লিকেচন ৰাউণ্ড-ট্ৰিপ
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

## ইণ্টাৰফেছৰ বিৱৰণ

- `ParserCfg`: প্ৰবাহীয় বিশ্লেষণৰ সীমাৰ গঠন, য'ত `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` আৰু `max_snippet_byte` আছে
- `MimeParser`: প্ৰবাহীয় বিশ্লেষণ অৱস্থা-যন্ত্ৰ, য'ত `new`, `feed`, `finish` আছে
- `ParsedMail`: বিশ্লেষণৰ ফলাফল, য'ত `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` আৰু `attachment_li` আছে
- `AttachmentMeta`: সংযুক্তৰ মেটা-ডাটা, য'ত `part_idx`, `file_name`, `content_type`, `disposition`, `offset` আৰু `len` আছে
- `decode_rfc2047`: শূন্য-ৰেগেক্স RFC 2047 এনক'ডেড-ৱৰ্ড ডিক'ডিং, UTF-8, ASCII আৰু ISO-8859-1 নিৰাপদ ৰূপান্তৰৰ সুবিধা আছে
- `MailBuilder`: RFC 5322 মেছেজ নিৰ্মাতা, য'ত `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` আৰু `finish`ৰ সুবিধা আছে
- `DotStuffer`: SMTP ড'ট-ষ্টাফিং অৱস্থা-যন্ত্ৰ, য'ত `new`, `push`, `finish` আছে
- `DotUnstuffer`: SMTP ড'ট-ডি-ডুপ্লিকেচন অৱস্থা-যন্ত্ৰ, য'ত `new`, `push` আছে, `DotStep` ঘূৰাই দিয়ে যিটো সমাপ্তি হৈছে নে নাই আৰু খৰচ কৰা বাইটৰ সংখ্যা বুজায়
- `Error`: ত্ৰুটি এনাম, য'ত `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` আৰু `InvalidDotStream` আছে
