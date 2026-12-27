# DNS မက်ဆေ့ချ် ဝိုင်ယာပုံစံ Encode/Decode

`no_std` ပတ်ဝန်းကျင်အတွက် DNS မက်ဆေ့ချ် encode/decode လိုက်ဘရေး၊ `alloc` မှ မူတည်ပြီး `serde` နှင့် regex မမူတည်။ Message header၊ question section၊ resource records၊ domain name compression၊ oversized text segmentation နှင့် TCP length-prefixed frame များကို ဖုံးအုပ်ပြီး decode လုပ်ငန်းစဉ်တွင် compression pointer jump count နှင့် direction ကို သင့်တင့်စွာ ကန့်သတ်ထားသည်။

## Features

- `A`၊ `AAAA`၊ `NS`၊ `CNAME`၊ `PTR`၊ `MX`၊ `TXT`၊ `SOA`၊ `SRV`၊ `TLSA`၊ `CAA`၊ `HINFO`၊ `OPT` နှင့် မသိသော type `Raw` များကို ပြည့်စုံစွာ ထောက်ပံ့သည်
- Domain encode တွင် fixed stack capacity compression table ကို ဝါယင်လုပ်ထားပြီး heap hash table မလိုအပ်၊ RFC 2782 အရ `SRV` target domain အတွက် compression ကို ချိတ်ပိတ်ထားသည်
- Domain decode တွင် compression pointer သည် backward reference ဖြစ်ရမည်ဟု ကန့်သတ်ပြီး forward jump၊ self-reference၊ loop၊ over-limit jump၊ oversized label နှင့် oversized full name များကို အငြိတ်ခေါ်သည်
- Oversized `TXT` သည် character segment limit အရ အလိုအလျောက် split encode ဖြစ်ပြီး decode တွင် lossless concatenation၊ RSA-2048 public key record များကို တိုက်ရိုက် ထောက်ပံ့သည်
- `encode_with_limit` သည် limit ကျော်လွန်သည့်အခါ incomplete record များကို အလိုအလျောက် rollback ဖြစ်စေပြီး `TC` flag ကို ဖွင့်ကာ section count များကို မြှင့်တင်သည်
- `reverse_owner_key` reversed lowercase key နှင့် `normalize_name` normalization function များကို ဖြောင်ပေးပြီး ordered key-value storage နှင့် wildcard prefix fallback အတွက် အသုံးပြုနိုင်သည်
- `hinfo_rfc8482` helper construction နှင့် TCP length-prefixed frame encode/decode များကို ဖြောင်ပေးသည်

## အသုံးပြုနည်း

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Domain name normalization နှင့် reversed key ထုတ်ခြင်း
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Response message header ဖွဲ့စည်းခြင်း
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Oversized TXT ကို အလိုအလျောက် segment encode၊ RFC 8482 HINFO နှင့် EDNS0 OPT ထည့်သွင်းခြင်း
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

  // Encode/decode နှင့် TCP frame wrapping
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Message length ကို limit ဖြင့် ကန့်သတ်ပြီး အလိုအလျောက် TC ကို ဖွင့်ခြင်း
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Interface အချက်အလက်

### မက်ဆေ့ချ် နှင့် Frame

- `Message::encode` : complete DNS message ကို encode လုပ်ပြီး byte array ကို ပြန်ပေးသည်
- `Message::encode_with_limit` : byte limit အရ encode၊ limit ကျော်လွန်လျှင် current record ကို rollback၊ `TC` ကို ဖွင့်ပြီး subsequent records များကို truncate
- `Message::decode` : length၊ pointer safety၊ section record boundaries နှင့် trailing bytes များကို စစ်ဆေးပြီး `Message` အဖြစ် decode
- `encode_tcp_frame` : two-byte big-endian length prefix ကို ထည့်သွင်း၊ empty message နှင့် oversized message များကို အငြိတ်ခေါ်
- `decode_tcp_frame_len` : two-byte big-endian length prefix ကို ဖတ်၊ truncated prefix နှင့် zero length ကို အငြိတ်ခေါ်
- `hinfo_rfc8482` : `CPU` ကို `RFC8482`၊ `OS` ကို empty ဖြစ်အောင် `HINFO` record payload ကို ဖွဲ့စည်း

### Domain Name နှင့် Text

- `normalize_name` : label နှင့် full name length များကို စစ်ဆေး၊ single trailing dot ကို ဖယ်ရှားပြီး ASCII lowercase အဖြစ် ပြောင်း၊ root domain အတွက် empty string ပြန်ပေးသည်
- `reverse_owner_key` : label များကို reverse order စွာ ASCII lowercase bytes အဖြစ် ထုတ်ပြီး `\0` ဖြင့် separator နှင့် ending ဖြစ်စေ၊ root domain အတွက် empty byte array ပြန်ပေးသည်
- `encode_txt` : arbitrary length byte slice ကို multiple length-prefixed character segments အဖြစ် split လုပ်ပြီး buffer သို့ ရေး၊ empty input အတွက် single zero byte ကို ရေး
- `decode_txt` : consecutive character segments များကို ဖတ်ပြီး lossless concatenation ဖြင့် byte array အဖြစ် ပြန်

### Constants နှင့် Types

- Protocol constants : `HEADER_LEN`၊ `EDNS_UDP_MAX`၊ `MAX_LABEL_LEN`၊ `MAX_NAME_LEN`၊ `MAX_PTR_JUMP`၊ `CLASS_IN` နှင့် message header flag bits `FLAG_*`
- Enum types : `QType`၊ `RCode`၊ `RData`၊ `Error`
- Structs : `Header`၊ `Question`၊ `ResourceRecord`၊ `EdnsOpt`၊ `Message`
