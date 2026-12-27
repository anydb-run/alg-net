# mime_stream

एक-पास स्ट्रिमिंग RFC 5322 व MIME विश्लेषक, संदेश-निर्माती व SMTP डॉट-ट्रान्सपॅरेंट स्थितीमशीन.

ईमेल ग्रहण, निर्देशनांकन व वितरण पायरीसाठी; शून्य-regex अंमलबजावणेत कोडेवाक्डे डिकोडिंग, कोणत्याही बाइट-सीमांवर स्ट्रिमिंग विश्लेषण, अटॅचमेंटची मूळ-बाइट offset ओळख, हेडर इंजेक्शन संरक्षण व डॉट-स्टफिंग/अनस्टफिंग.

## वैशिष्ट्ये

- एक-पास स्ट्रिमिंग परिमित-स्थितीमशीन (FSM); कोणत्याही बाइट-खंडात फीडिंग समर्थित, आउटपुट संपूर्ण-पॅकेट विश्लेषणाशी सुसंगत
- envlope fields, loop count व plain-text abstract काढणे; abstract ला UTF-8 वर्ण-सीमेवर सुरक्षितपणे कपात करणे
- बहुस्तरीय `multipart` अटॅचमेंट्सची मूळ बाइट-प्रवाहातील सुरुवाती-समाप्ती interval नोंदवणे, अटॅचमेंट-बॉडी कॅश केली जात नाही
- अति-लांब single header, total header byte मर्यादा ओलांड व अति-गहन nesting कठोरपणे बंद करणे
- शून्य-regex RFC 2047 कोडेवाक्डे डिकोडिंग; Base64, Quoted-Printable व शेजारील-शब्द whitespace folding समर्थित
- मानक RFC 5322 संदेश-निर्माती; हेडर-नाव व हेडर-मूल्यतील CRLF इंजेक्शन थांबवते
- शून्य-allocation SMTP RFC 5321 डॉट-स्टफिंग व अनस्टफिंग स्थितीमशीन; खर्च केलेली बाइट-संख्या अचूकपणे परतवते

## वापराचा दाखिला

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // मानक RFC 5322 संदेश तयार करणे
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // लहान खंडांतून स्ट्रिमिंग विश्लेषकाकडे फीड करणे
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 कोडेवाक्डे स्वतंत्रपणे डिकोड करणे
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP डॉट-स्टफिंग व अनस्टफिंग round-trip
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

## इंटरफेस वर्णन

- `ParserCfg`: स्ट्रिमिंग विश्लेषण मर्यादा कॉन्फिग; `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` व `max_snippet_byte` समाविष्ट
- `MimeParser`: स्ट्रिमिंग विश्लेषण स्थितीमशीन; `new`, `feed`, `finish` प्रदान करते
- `ParsedMail`: विश्लेषण निकाल; `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` व `attachment_li` समाविष्ट
- `AttachmentMeta`: अटॅचमेंट मेटाडेटा; `part_idx`, `file_name`, `content_type`, `disposition`, `offset` व `len` समाविष्ट
- `decode_rfc2047`: शून्य-regex RFC 2047 कोडेवाक्डे डिकोडिंग; UTF-8, ASCII व ISO-8859-1 सुरक्षित रूपांतरण समर्थित
- `MailBuilder`: RFC 5322 संदेश-निर्माती; `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` व `finish` समर्थित
- `DotStuffer`: SMTP डॉट-स्टफिंग स्थितीमशीन; `new`, `push`, `finish` प्रदान करते
- `DotUnstuffer`: SMTP डॉट-अनस्टफिंग स्थितीमशीन; `new`, `push` प्रदान करते, `DotStep` परतवून समाप्ती स्थिती व खर्च केलेली बाइट-संख्या दर्शवते
- `Error`: त्रुटी enum; `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` व `InvalidDotStream` समाविष्ट
