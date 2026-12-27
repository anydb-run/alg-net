# mime_stream

एकल-पास स्ट्रीमिंग RFC 5322 और MIME पार्सर, मैसेज बिल्डर और SMTP डॉट-ट्रांसपेरेंसी स्टेट मशीन।

ईमेल रिसेप्शन, इंडेक्सिंग और डिलीवरी पाइपलाइन के लिए, शून्य रेगुलर एक्सप्रेशन के साथ एन्कोडेड वर्ड डिकोडिंग, किसी भी बाइट बाउंड्री पर स्ट्रीमिंग पार्सिंग, अटैचमेंट के मूल ऑफ़सेट की पहचान, हेडर इंजेक्शन रोक और डॉट-स्टफिंग अनस्टफिंग।

## विशेषताएँ

- एकल-पास स्ट्रीमिंग फाइनाइट स्टेट मशीन, किसी भी बाइट चंक को फ़ीड करने का समर्थन, आउटपुट पूर्ण-पैकेट पार्सिंग से सटीक मेल खाता है
- एनवेलॉप फ़ील्ड, Received हेडर काउंट और प्लेन-टेक्स्ट सारांश निकालना, सारांश को UTF-8 कैरेक्टर बाउंड्री पर सुरक्षित रूप से कट करना
- बहुस्तरीय `multipart` अटैचमेंट के मूल बाइट स्ट्रीम में प्रारंभ और समाप्ति रेंज को सटीक रिकॉर्ड करना, अटैचमेंट बॉडी कैश नहीं करना
- अत्यधिक लंबे एकल हेडर, कुल हेडर बाइट सीमा और अत्यधिक गहरे नेस्टिंग को सख्ती से रोकना
- शून्य रेगुलर एक्सप्रेशन के साथ RFC 2047 एन्कोडेड वर्ड डिकोडिंग, Base64, Quoted-Printable और आस-पास वर्डों के बीच वाइटस्पेस फ़ोल्डिंग समर्थित
- मानक RFC 5322 मैसेज बिल्डर, हेडर नाम और हेडर वैल्यू में CRLF इंजेक्शन रोक
- शून्य-अलोकेशन SMTP RFC 5321 डॉट-स्टफिंग और डॉट-अनस्टफिंग स्टेट मशीन, खपत किए गए बाइट्स की सटीक संख्या लौटाना

## उपयोग डेमो

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // मानक RFC 5322 मैसेज बनाएँ
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // छोटे चंक में स्ट्रीम करके पार्सर को फ़ीड करें
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 एन्कोडेड वर्ड को स्वतंत्र रूप से डिकोड करें
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP डॉट-स्टफिंग और अनस्टफिंग राउंड-ट्रिप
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

## इंटरफ़ेस विवरण

- `ParserCfg`: स्ट्रीमिंग पार्सिंग की ऊपरी सीमा का कॉन्फ़िगरेशन, जिसमें `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` और `max_snippet_byte` शामिल हैं
- `MimeParser`: स्ट्रीमिंग पार्सिंग स्टेट मशीन, जो `new`, `feed`, `finish` प्रदान करती है
- `ParsedMail`: पार्सिंग परिणाम, जिसमें `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` और `attachment_li` शामिल हैं
- `AttachmentMeta`: अटैचमेंट मेटाडेटा, जिसमें `part_idx`, `file_name`, `content_type`, `disposition`, `offset` और `len` शामिल हैं
- `decode_rfc2047`: शून्य रेगुलर एक्सप्रेशन के साथ RFC 2047 एन्कोडेड वर्ड डिकोडिंग, UTF-8, ASCII और ISO-8859-1 का सुरक्षित रूपांतरण समर्थित
- `MailBuilder`: RFC 5322 मैसेज बिल्डर, जो `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` और `finish` समर्थित करता है
- `DotStuffer`: SMTP डॉट-स्टफिंग स्टेट मशीन, जो `new`, `push`, `finish` प्रदान करती है
- `DotUnstuffer`: SMTP डॉट-अनस्टफिंग स्टेट मशीन, जो `new`, `push` प्रदान करती है, `DotStep` लौटाती है जो समाप्ति संकेत और खपत किए गए बाइट्स की संख्या बताती है
- `Error`: त्रुटि एन्यूम, जिसमें `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` और `InvalidDotStream` शामिल हैं
