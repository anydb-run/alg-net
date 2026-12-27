# mime_stream

एकल-पास स्ट्रिमिङ RFC 5322 र MIME पार्सर, सन्देश निर्माता तथा SMTP डट-ट्रान्सपेरेन्ट स्टेट मेसिन।

ईमेल ग्रहण, अनुक्रमण र डिलिभरी लिङ्कका लागि, शून्य रेगुलर एक्सप्रेसनमा आधारित कोडित शब्द डिकोडिङ, मनपरि बाइट सीमासहितको स्ट्रिमिङ पार्सिङ, अट्याचमेन्टको मूल अफसेट पहिचान, हेडर इन्जेक्सन सुरक्षा र डट दोहोर्याइ हटाउने सुविधा।

## विशेषताहरू

- एकल-पास स्ट्रिमिङ सीमित-अवस्था मेसिन, मनपरि बाइट खण्डमा इनपुट दिन सक्षम, र आउटपुट सम्पूर्ण प्याकेट पार्सिङसँग मेल खान्छ।
- एनभलप फिल्ड निकाल्ने, लूप गणना र प्लेन-टेक्स्ट सारांश तयार गर्ने; सारांश UTF-8 अक्षरको सीमाअनुसार सुरक्षित रूपमा काटिन्छ।
- मल्टिपार्टका धेरै तहका अट्याचमेन्टको मूल बाइट स्ट्रिममा सुरु र अन्त्यको दायरा सटीक रूपमा रेकर्ड गर्छ, अट्याचमेन्टको मूल सामग्री क्यास गर्दैन।
- अत्यधिक लामो एकल हेडर, कुल हेडर बाइटको सीमा र अत्यधिक गहिरो नेस्टिङलाई कडाइका साथ रोक्छ।
- शून्य रेगुलर एक्सप्रेसनमा आधारित RFC 2047 कोडित शब्द डिकोडिङ, Base64, Quoted-Printable र छेउछाउका शब्दबीचको खाली ठाउँ सङ्कुचनलाई समर्थन गर्छ।
- RFC 5322 सन्देश निर्मातालाई मानकीकृत गर्छ, हेडर नाम र मानमा हुने CRLF इन्जेक्सन रोक्छ।
- शून्य-अलोकेसन SMTP RFC 5321 डट दोहोर्याइ र हटाउने स्टेट मेसिन, उपभोग भएका बाइटको सङ्ख्या सटीक रूपमा फिर्ता गर्छ।

## प्रयोग प्रदर्शन

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // मानक RFC 5322 सन्देश निर्माण गर्नुहोस्
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // साना खण्डमा स्ट्रिमिङ रूपमा पार्सरमा इनपुट दिनुहोस्
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 कोडित शब्द स्वतन्त्र रूपमा डिकोड गर्नुहोस्
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP डट दोहोर्याइ र हटाउने प्रक्रिया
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

## इन्टरफेस विवरण

- `ParserCfg`: स्ट्रिमिङ पार्सिङको सीमा सम्बन्धी कन्फिगरेसन, जसमा `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` र `max_snippet_byte` समावेश छन्।
- `MimeParser`: स्ट्रिमिङ पार्सिङ स्टेट मेसिन, जसले `new`, `feed` र `finish` उपलब्ध गराउँछ।
- `ParsedMail`: पार्सिङ परिणाम, जसमा `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` र `attachment_li` समावेश छन्।
- `AttachmentMeta`: अट्याचमेन्टको मेटाडेटा, जसमा `part_idx`, `file_name`, `content_type`, `disposition`, `offset` र `len` समावेश छन्।
- `decode_rfc2047`: शून्य रेगुलर एक्सप्रेसनमा आधारित RFC 2047 कोडित शब्द डिकोडिङ, UTF-8, ASCII र ISO-8859-1 को सुरक्षित रूपान्तरणलाई समर्थन गर्छ।
- `MailBuilder`: RFC 5322 सन्देश निर्माता, जसले `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` र `finish` समर्थन गर्छ।
- `DotStuffer`: SMTP डट दोहोर्याइ स्टेट मेसिन, जसले `new`, `push` र `finish` उपलब्ध गराउँछ।
- `DotUnstuffer`: SMTP डट हटाउने स्टेट मेसिन, जसले `new` र `push` उपलब्ध गराउँछ, साथै `DotStep` फिर्ता गरेर प्रक्रिया सकिएको छ कि छैन र उपभोग भएका बाइटको सङ्ख्या जनाउँछ।
- `Error`: त्रुटि समुच्चय, जसमा `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` र `InvalidDotStream` समावेश छन्।
