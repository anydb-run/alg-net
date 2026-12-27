# DNS செய்தி வயர் ஃபோரம்ட் ஓடிங்/டிகோடிங்

`no_std` சூழலிலான DNS செய்தி ஓடிங்/டிகோடிங் நூலகம்; `alloc`-ஐச் சார்ந்து, `serde` அல்லது regex-ஐச் சாராது. செய்தித் தலை, கேள்விப் பிரிவு, வளப் பதிவுகள், டொமைன் சுருக்கம், நீளமான உரை பகுதாக்கம், TCP நீள முன்வரி கட்டமைப்பு ஆகியவற்றை உள்ளடக்கியது; டிகோடிங் நிலையில் சுருக்கம் சுட்டிகளின் துப்பி எண்ணிக்கையும் திசையும் கட்டையாகக் கட்டுப்படுத்தப்படுகின்றன.

## அம்சங்கள்

- முழுமையாக `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` மற்றும் தெரியாத வகை `Raw` ஆகியவற்றை ஆதரிக்கிறது
- டொமைன் ஆக்கோடிங்-இல் நிலையான ஸ்டேக் கொள்ளவைத்த சுருக்கப் பட்டி உள்ளமைக்கப்பட்டுள்ளது; ஹீப் மீதான ஹாஷ் டேபிள் தேவையில்லை; மேலும் RFC 2782-க்கு அமைவாக `SRV` இலக்கு டொமைனுக்கு சுருக்கம் தடைசெய்யப்பட்டுள்ளது
- டொமைன் டிகோடிங்-இல் சுருக்கம் சுட்டிகள் கண்டிப்பாக முன்னோக்கமான பின்சுட்டிகளாக இருக்க வேண்டும்; பின்னோக்குத் துப்பி, சுய-குறிப்பு, வட்டப் பாதை, மேல்மட்டு தாண்டிய துப்பி, நீளமான லேபிள், நீளமான முழுப் பெயர் ஆகியவை திருத்துக்கப்படுகின்றன
- நீளமான `TXT` தானாகவே எழுத்துப்பகுதி எல்லைக்கு ஏற்ப பிரிக்கப்பட்டு ஆக்கோடிங் செய்யப்படுகிறது; டிகோடிங் போது இழப்பிலா இணைப்பு; RSA-2048 பொது விசை பதிவுகளுக்கு நேரடியான ஆதரவு
- `encode_with_limit` எல்லை தாண்டும்போது முழுமையாத பதிவுகளைத் தானாகவே பின்செய்து, `TC` அடையாளத்தை அமைத்து, ஒவ்வொரு பிரிவின் எண்ணிக்கைகளையும் புதுப்பிக்கிறது
- `reverse_owner_key` தலைகீழ் சிறிய எழுத்து விசையையும், `normalize_name` மானிப்படுத்தல் செயல்பாட்டையும் வழங்குகிறது; வரிசைப்படுத்தப்பட்ட விசை-மதிப்பு சேமிப்பு மற்றும் விலாக்கோடு முன்சொற்பத அமைதிக்கு (wildcard prefix fallback) ஏற்றது
- `hinfo_rfc8482` உதவி உருவாக்கம் மற்றும் TCP நீள முன்வரி கட்டமைப்பு ஓடிங்/டிகோடிங்

## பயன்பாடு

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // டொமைன் மானிப்படுத்தல் மற்றும் தலைகீழ் விசை உருவாக்கம்
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // பதில் செய்தித் தலை உருவாக்கம்
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // நீளமான TXT தானாகவே பகுதி ஆக்கோடிங்; RFC 8482 HINFO மற்றும் EDNS0 OPT உடன்
  let dkim = format!("v=DKIM1; k=rsa; p={}", "A".repeat(382));
  let msg = Message {
    header,
    question_li: vec![Question {
      name: owner.clone(),
      qtype: QType::A.code(),
      qclass: CLASS_IN,
    }],
    answer_li: vec![
      ResourceRecord {
        name: owner.clone(),
        rclass: CLASS_IN,
        ttl: 300,
        rdata: RData::A([93, 184, 216, 34]),
      },
      ResourceRecord {
        name: "default._domainkey.example.com".to_owned(),
        rclass: CLASS_IN,
        ttl: 300,
        rdata: RData::Txt(dkim.into_bytes()),
      },
      ResourceRecord {
        name: owner,
        rclass: CLASS_IN,
        ttl: 3600,
        rdata: hinfo_rfc8482(),
      },
    ],
    authority_li: Vec::new(),
    additional_li: vec![ResourceRecord::opt(
      EDNS_UDP_MAX,
      0x0000_8000,
      vec![EdnsOpt {
        code: 10,
        data: vec![1, 2, 3, 4],
      }],
    )],
  };

  // ஓடிங்/டிகோடிங் மற்றும் TCP கட்டமைப்பு பொதியமைப்பு
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // செய்தி நீளம் கட்டுப்படுத்தல் மற்றும் தானாக `TC` அமைத்தல்
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## இடைமுக விளக்கம்

### செய்திகள் மற்றும் கட்டமைப்புகள்

- `Message::encode`: முழு DNS செய்தியையும் ஆக்கோடிங் செய்து பைட் வரிசையைத் தருகிறது
- `Message::encode_with_limit`: பைட் எல்லைக்கு ஏற்ப ஆக்கோடிங்; எல்லை தாண்டும்போது தற்போதைய பதிவைப் பின்செய்து, `TC`-ஐ அமைத்து, பின்வரும் பதிவுகளை வெட்டுகிறது
- `Message::decode`: நீளம், சுட்டி பாதுகாப்பு, ஒவ்வொரு பிரிவின் பதிவு எல்லைகள், பின்புள்ள பைட்டுகள் ஆகியவற்றைச் சரிபார்த்த பின் `Message` ஆக டிகோடிங் செய்கிறது
- `encode_tcp_frame`: இரண்டு-பைட் பெரிய-முன் (big-endian) நீள முன்வரியைச் சேர்க்கிறது; காலி செய்தியையும் நீளமான செய்தியையும் திருத்துகிறது
- `decode_tcp_frame_len`: இரண்டு-பைட் பெரிய-முன் (big-endian) நீள முன்னொட்டைப் படிக்கிறது; அரைகட்டப்பட்ட முன்னொட்டையும் பூஜ்ஜிய நீளத்தையும் நிராகரிக்கிறது
- `hinfo_rfc8482`: `CPU` மதிப்பு `RFC8482`-ஆகவும், `OS` காலியாகவும் அமைக்கப்பட்ட `HINFO` பதிவு சுமைப் பொருளை உருவாக்குகிறது

### டொமைன்கள் மற்றும் உரை

- `normalize_name`: லேபிள் மற்றும் முழுப் பெயர் நீளங்களைச் சரிபார்த்து, ஒரு அளவுக்கு (single trailing dot) நீக்கி, ASCII சிறிய எழுத்துகளுக்கு மாற்றுகிறது; மூல டொமைன் காலி எழுத்துத்தொடரைத் தருகிறது
- `reverse_owner_key`: லேபிள்களைத் தலைகீழ் வரிசையில் ASCII சிறிய எழுத்து பைட்டுகளாக வெளியிட்டு, `\0`-ஆல் பிரித்தும் முடித்தும்; மூல டொமைன் காலி பைட் வரிசையைத் தருகிறது
- `encode_txt`: எந்தவொரு நீளமுள்ள பைட் துண்டையும் பல நீளமுன்வரி எழுத்துப்பகுதிகளாகப் பிரித்து பேபராட்டருக்கு எழுதுகிறது; காலி உள்ளீடு ஒரு பூஜ்ஜிய பைட்டை எழுதுகிறது
- `decode_txt`: தொடர் எழுத்துப்பகுதிகளைப் படித்து இழப்பிலா இணைப்பால் பைட் வரிசையைத் தருகிறது

### நிலைமாறிகள் மற்றும் வகைகள்

- நெறிப்படுத்தல் நிலைமாறிகள்: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` மற்றும் செய்தித் தலை அடையாளங்கள் `FLAG_*`
- எண்மய வகைகள்: `QType`, `RCode`, `RData`, `Error`
- கட்டமைப்புகள்: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
