# mime_stream

એક પાસ સ્ટ્રીમિંગ RFC 5322 અને MIME પાર્સર, મેસેજ બિલ્ડર અને SMTP ડોટ-ટ્રાન્સપેરન્ટ સ્ટેટ મશીન.

ઇમેઇલ સ્વીકાર, ઇન્ડેક્સિંગ અને ડિલિવરી લિંક માટે; શૂન્ય રેગ્યુલર એક્સપ્રેશન દ્વારા એન્કોડેડ શબ્દ ડિકોડિંગ, કોઈ પણ બાઇટ બોર્ડર પર સ્ટ્રીમિંગ પાર્સિંગ, એટેચમેન્ટ ઓરિજિનલ ઓફસેટ ઓળખ, હેડર ઇન્જેક્શન સુરક્ષા અને ડોટ-ડુપ્લિકેશન દૂર કરવી.

## લક્ષણો

- એક પાસ સ્ટ્રીમિંગ ફાઇનાઇટ સ્ટેટ મશીન, કોઈ પણ બાઇટ ચંકમાં ઇનપુટ આપવા સમર્થ, આઉટપુટ સમગ્ર પેકેટ પાર્સિંગ જેવું જ
- એનવલોપ ફિલ્ડ, લૂપ કાઉન્ટ અને પ્લેન ટેક્સ્ટ સારાંશ નીકળે, સારાંશ UTF-8 કેરેક્ટર બોર્ડર પ્રમાણે સુરક્ષિત રીતે કપાય
- ક્રિતિયાદિ `multipart` એટેચમેન્ટના ઓરિજિનલ બાઇટ સ્ટ્રીમમાં શરૂ અને અંતના વિસ્તારો ચોકસાઈથી નોંધાય, એટેચમેન્ટ બોડી કૅશ કરવામાં આવતી નથી
- અતિલાંબ એકલ હેડર, કુલ હેડર બાઇટ મર્યાદા અને અતિઊંડી નેસ્ટિંગને કડકતાથી રોકાય
- શૂન્ય રેગ્યુલર એક્સપ્રેશન RFC 2047 એન્કોડેડ શબ્દ ડિકોડિંગ, Base64, Quoted-Printable અને પાસેના શબ્દોના વાળેઝ્ સ્પેસ ફોલ્ડિંગ સમર્થિત
- માનક RFC 5322 મેસેજ બિલ્ડર, હેડર નામ અને હેડર મૂલ્યમાં CRLF ઇન્જેક્શન રોકાય
- શૂન્ય એલોકેશન SMTP RFC 5321 ડોટ-ડુપ્લિકેશન અને ડુપ્લિકેટ દૂર કરવાનું સ્ટેટ મશીન, વપરાયેલા બાઇટની સંખ્યા ચોકસાઈથી પાછી આપે

## ઉપયોગનું દ�

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // RFC 5322 પ્રમાણિત મેસેજ બનાવો
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // નાના ટુકડામાં સ્ટ્રીમિંગ પાર્સરને ફીડ કરો
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 એન્કોડેડ શબ્દની સ્વતંત્ર ડિકોડિંગ કરો
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP ડોટ-ડબલિંગ અને ડુપ્લિકેશન-રિમૂવલ રાઉન્ડટ્રિપ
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

## ઇન્ટરફેસ વિગત

- `ParserCfg` : સ્ટ્રીમિંગ પાર્સિંગ મહત્તમ મર્યાદા સેટિંગ, જેમાં `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` અને `max_snippet_byte` સામેલ છે
- `MimeParser` : સ્ટ્રીમિંગ પાર્સિંગ સ્ટેટ મશીન, જે `new`, `feed`, `finish` પ્રદાન કરે છે
- `ParsedMail` : પાર્સિંગ પરિણામ, જેમાં `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` અને `attachment_li` સામેલ છે
- `AttachmentMeta` : એટેચમેન્ટ મેટાડેટા, જેમાં `part_idx`, `file_name`, `content_type`, `disposition`, `offset` અને `len` સામેલ છે
- `decode_rfc2047` : રેગ્યુલર એક્સપ્રેશન વિના RFC 2047 એન્કોડેડ શબ્દ ડિકોડિંગ, UTF-8, ASCII અને ISO-8859-1 સેફ કન્વર્ઝન સપોર્ટ
- `MailBuilder` : RFC 5322 મેસેજ બિલ્ડર, જે `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` અને `finish` સપોર્ટ કરે છે
- `DotStuffer` : SMTP ડોટ-ડબલિંગ સ્ટેટ મશીન, જે `new`, `push`, `finish` પ્રદાન કરે છે
- `DotUnstuffer` : SMTP ડોટ-ડુપ્લિકેશન-રિમૂવલ સ્ટેટ મશીન, જે `new`, `push` પ્રદાન કરે છે અને `DotStep` રિટર્ન કરે છે જે સૂચવે છે કે શું સમાપ્ત થયું છે અને કેટલા બાઇટ્સ વપરાયા છે
- `Error` : એરર એન્યુમ, જેમાં `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` અને `InvalidDotStream` સામેલ છે
