# DNS পেইজাৰ লাইন-ফৰ্মেট এনকোডিং-ডিকোডিং

`no_std` পৰিৱেশৰ বাৰে DNS পেইজাৰ এনকোডিং-ডিকোডিং লাইব্ৰেৰী, `alloc`-ৰ ওপৰত নিৰ্ভৰশীল, `serde` আৰু ৰেগুলাৰ এক্সপ্ৰেছনৰ ওপৰত নিৰ্ভৰশীল নহয়। মেছেজ হেডাৰ, কুৱেচন ছেগমেণ্ট, ৰিছৰ্চ ৰেকৰ্ড, ড'মেইন নেম কম্প্ৰেছন, অতিদীৰ্ঘ টেক্সটৰ সেগমেণ্টেচন আৰু TCP দৈৰ্ঘ্য-প্ৰিফিক্স ফ্ৰেমক ধৰন কৰে; ডিকোডিংৰ পৰ্যায়ত কম্প্ৰেছন পইণ্টাৰৰ জাম্পৰ সংখ্যা আৰু দিশ কঠোৰভাৱে সীমাবদ্ধ কৰে।

## বৈশিষ্ট্যসমূহ

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` আৰু অজ্ঞাত টাইপ `Raw`—সকলো সম্পূৰ্ণৰূপে সমৰ্থিত
- ড'মেইন নেম এনকোডিংত ইনবিল্ট স্থিৰ ষ্টেক-ক্ষমতাৰ কম্প্ৰেছন টেবুল আছে, হিপত হেছ টেবুলৰ প্ৰয়োজন নহয়; RFC 2782 অনুসৰি `SRV`-ৰ লক্ষ্য ড'মেইন নেমৰ বাবে কম্প্ৰেছন নিষিদ্ধ
- ড'মেইন নেম ডিকোডিংত কম্প্ৰেছন পইণ্টাৰক কঠোৰভাৱে আগফালে ইংগিত কৰিবলৈ বাধ্য কৰায়; আগফালে জাম্প, নিজকেই ইংগিত কৰা, লুপ, সীমা অতিক্ৰম কৰা জাম্প, অতিদীৰ্ঘ লেবেল আৰু অতিদীৰ্ঘ সম্পূৰ্ণ নেম প্ৰত্যাখ্যান কৰে
- অতিদীৰ্ঘ `TXT` স্বয়ংক্ৰিয়ভাৱে অক্ষৰ-সেগমেণ্টৰ সৰ্বাধিক দৈৰ্ঘ্য অনুসৰি বিভক্ত কৰি এনকোড কৰে; ডিকোডিংৰ সময়ত কোনো তথ্য হেৰোৱা নোহোৱাকৈ পুনৰ সংযোজন কৰে, পোনপটীয়াকৈ RSA-2048 পাব্লিক-কী ধৰণৰ ৰেকৰ্ড সমৰ্থন কৰে
- `encode_with_limit`-এ সীমা অতিক্ৰম হ'লে অসম্পূৰ্ণ ৰেকৰ্ড স্বয়ংক্ৰিয়ভাৱে ৰোলবেক কৰে, `TC` ফ্লেগ সেট কৰে আৰু প্ৰতিটো ছেগমেণ্টৰ গণনা আপডেট কৰে
- `reverse_owner_key` নামৰ প্ৰতিলোম-ক্ৰমৰ ল'ৰ কী আৰু `normalize_name` নামৰ নৰ্মেলাইজেচন ফাংচন প্ৰদান কৰে, যাৰ ফলত ক্ৰমবদ্ধ কী-ভেলু ষ্ট'ৰেজ আৰু ৱাইল্ডকাৰ্ড প্ৰিফিক্স ৰিট্ৰেইট সহজ হয়
- `hinfo_rfc8482` সহায়ক ফাংচনৰ জৰিয়তে `HINFO` ৰেকৰ্ড নিৰ্মাণ আৰু TCP দৈৰ্ঘ্য-প্ৰিফিক্স ফ্ৰেমৰ এনকোডিং-ডিকোডিং প্ৰদান কৰে

## ব্যৱহাৰ

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // ড'মেইন নেম নৰ্মেলাইজেচন আৰু প্ৰতিলোম-ক্ৰমৰ কী সৃষ্টি
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // ৰেছপ'ন্স মেছেজ হেডাৰ নিৰ্মাণ
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // অতিদীৰ্ঘ TXT স্বয়ংক্ৰিয়ভাৱে সেগমেণ্ট কৰি এনকোড, লগতে RFC 8482 HINFO আৰু EDNS0 OPT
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

  // এনকোডিং-ডিকোডিং আৰু TCP ফ্ৰেম এনকেপচন
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // পেইজাৰৰ দৈৰ্ঘ্য সীমাবদ্ধ কৰি স্বয়ংক্ৰিয়ভাৱে TC সেট কৰা
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## ইণ্টাৰফেচৰ ব্যাখ্যা

### পেইজাৰ আৰু ফ্ৰেম

- `Message::encode`: সম্পূৰ্ণ DNS পেইজাৰ এনকোড কৰি বাইট এৰে ঘূৰাই দিয়ে
- `Message::encode_with_limit`: বাইটৰ সৰ্বাধিক সীমা অনুসৰি এনকোড কৰে; সীমা অতিক্ৰম হ'লে বৰ্তমানৰ ৰেকৰ্ড ৰোলবেক কৰে, `TC` সেট কৰে আৰু পৰৱৰ্তী ৰেকৰ্ডসমূহ কাটি পেলায়
- `Message::decode`: দৈৰ্ঘ্য, পইণ্টাৰৰ সুৰক্ষা, প্ৰতিটো ৰেকৰ্ডৰ সীমা আৰু অন্তৰাল বাইট পৰীক্ষা কৰি `Message`-লৈ ডিকোড কৰে
- `encode_tcp_frame`: দুটা বাইটৰ বেগ-এণ্ডিয়ান দৈৰ্ঘ্য-প্ৰিফিক্স যোগ কৰে; খালী পেইজাৰ আৰু অতিদীৰ্ঘ পেইজাৰ প্ৰত্যাখ্যান কৰে
- `decode_tcp_frame_len`: দুটা বাইটৰ বেগ-এণ্ডিয়ান দৈৰ্ঘ্য-প্ৰিফিক্স পঢ়ে; আধা-কাটা প্ৰিফিক্স আৰু শূন্য দৈৰ্ঘ্য প্ৰত্যাখ্যান কৰে
- `hinfo_rfc8482`: `CPU` হিচাপে `RFC8482` আৰু `OS` খালী থকা `HINFO` ৰেকৰ্ডৰ পেল'ড নিৰ্মাণ কৰে

### ড'মেইন নেম আৰু টেক্সট

- `normalize_name`: লেবেল আৰু সম্পূৰ্ণ নেমৰ দৈৰ্ঘ্য পৰীক্ষা কৰে, শেষৰ এটা মাত্ৰ বিন্দু আঁতৰায় আৰু ASCII ল'ৰলৈ ৰূপান্তৰ কৰে; ৰুট ড'মেইন নেমেৰে খালী ষ্ট্ৰিং ঘূৰাই দিয়ে
- `reverse_owner_key`: লেবেলসমূহ প্ৰতিলোম ক্ৰমত ASCII ল'ৰ বাইট হিচাপে আউটপুট কৰে আৰু প্ৰতিটোৰ মাজত `\0` ৰাখে, শেষতো `\0` যোগ কৰে; ৰুট ড'মেইন নেমেৰে খালী বাইট এৰে ঘূৰাই দিয়ে
- `encode_txt`: যিকোনো দৈৰ্ঘ্যৰ বাইট স্লাইচক বহুতো দৈৰ্ঘ্য-প্ৰিফিক্সযুক্ত অক্ষৰ-সেগমেণ্টত বিভক্ত কৰি বাফাৰত লিখে; খালী ইনপুট হ'লে এটা শূন্য বাইট লিখে
- `decode_txt`: ক্ৰমাগত অক্ষৰ-সেগমেণ্টসমূহ পঢ়ি কোনো তথ্য হেৰোৱা নোহোৱাকৈ সংযোজন কৰি বাইট এৰে তৈয়াৰ কৰে

### ধ্ৰুৱক আৰু টাইপসমূহ

- প্ৰ'ট'কল ধ্ৰুৱকসমূহ: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` আৰু মেছেজ হেডাৰৰ ফ্লেগবোৰ `FLAG_*`
- এনুম টাইপসমূহ: `QType`, `RCode`, `RData`, `Error`
- ষ্ট্ৰাকচাৰসমূহ: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
