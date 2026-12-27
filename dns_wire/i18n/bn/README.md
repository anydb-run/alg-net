# DNS প্যাকেটের লাইন-ফরম্যাট এনকোডিং ও ডিকোডিং

`no_std` পরিবেশের DNS প্যাকেট এনকোডিং-ডিকোডিং লাইব্রেরি, `alloc`-এর ওপর নির্ভরশীল, `serde` ও রেগুলার এক্সপ্রেশনের ওপর নির্ভরশীল নয়। মেসেজ হেডার, কোয়েশন সেগমেন্ট, রিসোর্স রেকর্ড, ডোমেইন নাম কম্প্রেশন, অতিরিক্ত দীর্ঘ টেক্সটের সেগমেন্টেশন এবং TCP লেংথ-প্রিফিক্স ফ্রেমকে সমর্থন করে; ডিকোডিং পর্যায়ে কম্প্রেশন পয়েন্টারের জাম্পের সংখ্যা ও দিক কঠোরভাবে সীমাবদ্ধ করে।

## বৈশিষ্ট্য

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` এবং অজানা টাইপ `Raw`-এর পূর্ণাঙ্গ সমর্থন
- ডোমেইন এনকোডিংয়ে ইনবিল্ট স্থির-স্ট্যাক-ক্ষমতার কম্প্রেশন টেবিল রয়েছে, হিপ-ভিত্তিক হ্যাশ টেবিলের প্রয়োজন নেই; RFC 2782 অনুসারে `SRV`-এর টার্গেট ডোমেইনে কম্প্রেশন নিষিদ্ধ
- ডোমেইন ডিকোডিংয়ে কম্প্রেশন পয়েন্টারকে কঠোরভাবে সামনের দিকে নির্দেশ করতে হয়; পিছনে জাম্প, সেলফ-রেফারেন্স, লুপ, সীমা অতিক্রমকারী জাম্প, অতিরিক্ত দীর্ঘ লেবেল ও অতিরিক্ত দীর্ঘ সম্পূর্ণ নাম প্রত্যাখ্যান করে
- অতিরিক্ত দীর্ঘ `TXT` স্বয়ংক্রিয়ভাবে অক্ষর-সেগমেন্টের সর্বোচ্চ সীমা অনুসারে বিভক্ত হয়ে এনকোড হয়; ডিকোডিংয়ে কোনো তথ্য হারানো ছাড়াই সেগমেন্টগুলো একত্র করা হয়, ফলে সরাসরি RSA-2048 পাবলিক-কী ধরনের রেকর্ড সমর্থিত
- `encode_with_limit` সীমা অতিক্রম হলে অসম্পূর্ণ রেকর্ড স্বয়ংক্রিয়ভাবে রোলব্যাক করে, `TC` ফ্ল্যাগ সেট করে এবং প্রতিটি সেগমেন্টের গণনা আপডেট করে
- `reverse_owner_key` নামে বিপরীত ক্রমের ছোট-অক্ষরের কী এবং `normalize_name` নামে নর্মালাইজেশন ফাংশন প্রদান করে, যা ক্রমবদ্ধ কী-ভ্যালু স্টোরেজ ও ওয়াইল্ডকার্ড প্রিফিক্স রিট্রিট সহজ করে
- `hinfo_rfc8482` সহায়ক ফাংশনের মাধ্যমে `HINFO` তৈরি এবং TCP লেংথ-প্রিফিক্স ফ্রেমের এনকোডিং-ডিকোডিং সমর্থন করে

## ব্যবহার

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // ডোমেইন নাম নর্মালাইজ করা এবং বিপরীত ক্রমের কী তৈরি
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // রেসপন্স মেসেজ হেডার তৈরি
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // অতিরিক্ত দীর্ঘ TXT স্বয়ংক্রিয়ভাবে সেগমেন্ট করে এনকোড করা, সঙ্গে RFC 8482 HINFO ও EDNS0 OPT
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

  // এনকোডিং-ডিকোডিং এবং TCP ফ্রেম প্যাকেজিং
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // প্যাকেটের দৈর্ঘ্য সীমাবদ্ধ করে স্বয়ংক্রিয়ভাবে TC সেট করা
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## ইন্টারফেস বিবরণ

### প্যাকেট ও ফ্রেম

- `Message::encode`: পূর্ণাঙ্গ DNS প্যাকেট এনকোড করে বাইট অ্যারে ফেরত দেয়
- `Message::encode_with_limit`: বাইটের সর্বোচ্চ সীমা অনুসারে এনকোড করে; সীমা অতিক্রম হলে বর্তমান রেকর্ড রোলব্যাক করে, `TC` সেট করে এবং পরবর্তী রেকর্ডগুলো কাটে
- `Message::decode`: দৈর্ঘ্য, পয়েন্টারের নিরাপত্তা, প্রতিটি রেকর্ডের সীমা এবং অতিরিক্ত বাইট যাচাই করে `Message`-এ ডিকোড করে
- `encode_tcp_frame`: দুই-বাইটের বিগ-এন্ডিয়ান লেংথ প্রিফিক্স যোগ করে; শূন্য প্যাকেট ও অতিরিক্ত দীর্ঘ প্যাকেট প্রত্যাখ্যান করে
- `decode_tcp_frame_len`: দুই-বাইটের বিগ-এন্ডিয়ান লেংথ প্রিফিক্স পড়ে; অসম্পূর্ণ প্রিফিক্স ও শূন্য দৈর্ঘ্য প্রত্যাখ্যান করে
- `hinfo_rfc8482`: `CPU` হিসেবে `RFC8482` এবং `OS` শূন্য রেখে `HINFO` রেকর্ডের পেলোড তৈরি করে

### ডোমেইন ও টেক্সট

- `normalize_name`: লেবেল ও সম্পূর্ণ নামের দৈর্ঘ্য যাচাই করে, শেষের একটি ডট অপসারণ করে এবং ASCII ছোট-অক্ষরে রূপান্তর করে; রুট ডোমেইনের ক্ষেত্রে খালি স্ট্রিং ফেরত দেয়
- `reverse_owner_key`: লেবেলগুলো বিপরীত ক্রমে ASCII ছোট-অক্ষরের বাইট হিসেবে আউটপুট করে এবং প্রতিটির মধ্যে `\0` দিয়ে পৃথক করে, শেষেও `\0` যোগ করে; রুট ডোমেইনের ক্ষেত্রে খালি বাইট অ্যারে ফেরত দেয়
- `encode_txt`: যেকোনো দৈর্ঘ্যের বাইট স্লাইসকে লেংথ-প্রিফিক্সযুক্ত একাধিক অক্ষর-সেগমেন্টে বিভক্ত করে বাফারে লেখে; শূন্য ইনপুটের ক্ষেত্রে একটি শূন্য বাইট লেখে
- `decode_txt`: পরপর আসা অক্ষর-সেগমেন্টগুলো পড়ে কোনো তথ্য হারানো ছাড়াই বাইট অ্যারে হিসেবে একত্র করে

### ধ্রুবক ও টাইপ

- প্রোটোকল ধ্রুবক: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` এবং মেসেজ হেডারের ফ্ল্যাগবিট `FLAG_*`
- এনাম টাইপ: `QType`, `RCode`, `RData`, `Error`
- স্ট্রাকচার: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
