# mime_stream

RFC 5322-വും MIME-യും പാർസ് ചെയ്യാനുള്ള ഒറ്റ-പാസ് സ്ട്രീമിംഗ് പാർസർ, മെസേജ് കൺസ്ട്രക്ടർ, SMTP ഡോട്ട്-ട്രാൻസ്പറൻസി സ്റ്റേറ്റ് മെഷീൻ.

ഇമെയിൽ സ്വീകരണം, ഇൻഡെക്സിംഗ്, ഡെലിവറി ലിങ്കുകൾ എന്നിവയ്ക്കായി; റെഗുലർ എക്സ്പ്രഷനുകളില്ലാതെ എൻകോഡഡ് വേഡ് ഡീകോഡിംഗ്, ഏത് ബൈറ്റ് അതിർത്തിയിലും സ്ട്രീമിംഗ് പാർസിംഗ്, അറ്റാച്ച്‌മെന്റുകളുടെ ഒറിജിനൽ ഓഫ്‌സെറ്റ് നിർണയം, ഹെഡർ ഇൻജക്ഷൻ സംരക്ഷണം, ഡോട്ട് ഇരട്ടിപ്പും ഡ്യൂപ്ലിക്കേറ്റ് നീക്കവും.

## സവിശേഷതകൾ

- ഒറ്റ-പാസ് സ്ട്രീമിംഗ് ഫൈനൈറ്റ്-സ്റ്റേറ്റ് മെഷീൻ, ഏത് ബൈറ്റ് വലുപ്പത്തിലുള്ള ബ്ലോക്കുകളായി ഇൻപുട്ട് നൽകാൻ സാധിക്കുന്നു; ഔട്ട്പുട്ട് പൂർണ്ണ പാക്കേജ് പാർസിംഗിന്റേതിന് തുല്യമാണ്
- എൻവലോപ്പ് ഫീൽഡുകൾ, ലൂപ്പ് കൗണ്ടർ, പ്ലെയിൻ-ടെക്സ്റ്റ് സാമാനം എന്നിവ എക്സ്ട്രാക്ട് ചെയ്യുന്നു; സാമാനം UTF-8 ക്യാരക്ടർ അതിർത്തികളിൽ സുരക്ഷിതമായി ട്രങ്കേറ്റ് ചെയ്യുന്നു
- മൾട്ടി-ലെവൽ `multipart` അറ്റാച്ച്‌മെന്റുകളുടെ ഒറിജിനൽ ബൈറ്റ് സ്ട്രീമിലെ തുടക്ക-അവസാന പരിധികൾ കൃത്യമായി രേഖപ്പെടുത്തുന്നു; അറ്റാച്ച്‌മെന്റ് ബോഡി കാഷ് ചെയ്യുന്നില്ല
- അമിതദൈർഘ്യമുള്ള ഏകകാല ഹെഡർ, ഹെഡർ ബൈറ്റുകളുടെ ആകെ പരിധി, അമിതമായ നെസ്റ്റിംഗ് എന്നിവ കർശനമായി തടയുന്നു
- റെഗുലർ എക്സ്പ്രഷനുകളില്ലാതെ RFC 2047 എൻകോഡഡ് വേഡുകൾ ഡീകോഡ് ചെയ്യുന്നു; Base64, Quoted-Printable, അടുത്ത വേഡുകൾ തമ്മിലുള്ള വെറ്റ്‌സ്പേസ് ഫോൾഡിംഗ് എന്നിവ പിന്തുണയ്ക്കുന്നു
- സ്റ്റാൻഡേർഡ് RFC 5322 മെസേജ് കൺസ്ട്രക്ടർ; ഹെഡർ പേരുകളിലെയും മൂല്യങ്ങളിലെയും CRLF ഇൻജക്ഷൻ തടയുന്നു
- നോ-അലോക്കേഷൻ SMTP RFC 5321 ഡോട്ട്-ഡബ്ലിംഗ്, ഡ്യൂപ്ലിക്കേറ്റ് നീക്കം സ്റ്റേറ്റ് മെഷീൻ; ഉപയോഗിച്ച ബൈറ്റുകളുടെ എണ്ണം കൃത്യമായി തിരികെ നൽകുന്നു

## ഉപയോഗ ഉദാഹരണം

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // സ്റ്റാൻഡേർഡ് RFC 5322 മെസേജ് നിർമിക്കുക
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // ചെറിയ ബ്ലോക്കുകളായി പാർസറിലേക്ക് സ്ട്രീം ചെയ്യുക
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 എൻകോഡഡ് വേഡുകൾ സ്വതന്ത്രമായി ഡീകോഡ് ചെയ്യുക
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP ഡോട്ട്-ഡബ്ലിംഗ്, ഡ്യൂപ്ലിക്കേറ്റ് നീക്കം എന്നിവയുടെ റൗണ്ട്-ട്രിപ്പ്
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

## ഇന്റർഫേസ് വിശദീകരണം

- `ParserCfg`: സ്ട്രീമിംഗ് പാർസിംഗ് പരിധികളുടെ കോൺഫിഗറേഷൻ; `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth`, `max_snippet_byte` എന്നിവ ഉൾപ്പെടുന്നു
- `MimeParser`: സ്ട്രീമിംഗ് പാർസിംഗ് സ്റ്റേറ്റ് മെഷീൻ; `new`, `feed`, `finish` എന്നിവ നൽകുന്നു
- `ParsedMail`: പാർസിംഗ് ഫലം; `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet`, `attachment_li` എന്നിവ ഉൾപ്പെടുന്നു
- `AttachmentMeta`: അറ്റാച്ച്‌മെന്റ് മെറ്റാഡാറ്റ; `part_idx`, `file_name`, `content_type`, `disposition`, `offset`, `len` എന്നിവ ഉൾപ്പെടുന്നു
- `decode_rfc2047`: റെഗുലർ എക്സ്പ്രഷനുകളില്ലാതെ RFC 2047 എൻകോഡഡ് വേഡുകൾ ഡീകോഡ് ചെയ്യുന്നു; UTF-8, ASCII, ISO-8859-1 എന്നിവയിലേക്കുള്ള സുരക്ഷിതമായ കൺവേർഷൻ പിന്തുണയ്ക്കുന്നു
- `MailBuilder`: RFC 5322 മെസേജ് കൺസ്ട്രക്ടർ; `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text`, `finish` എന്നിവ പിന്തുണയ്ക്കുന്നു
- `DotStuffer`: SMTP ഡോട്ട്-ഡബ്ലിംഗ് സ്റ്റേറ്റ് മെഷീൻ; `new`, `push`, `finish` എന്നിവ നൽകുന്നു
- `DotUnstuffer`: SMTP ഡോട്ട്-ഡ്യൂപ്ലിക്കേറ്റ് നീക്കം സ്റ്റേറ്റ് മെഷീൻ; `new`, `push` എന്നിവ നൽകുന്നു, കൂടാതെ അവസാനിച്ചോ ഇല്ലോ എന്നും ഉപയോഗിച്ച ബൈറ്റുകളുടെ എണ്ണം എത്രയാണെന്നും സൂചിപ്പിക്കുന്ന `DotStep` തിരികെ നൽകുന്നു
- `Error`: എറർ എൻയൂമറേഷൻ; `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime`, `InvalidDotStream` എന്നിവ ഉൾപ്പെടുന്നു
