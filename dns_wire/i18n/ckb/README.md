# کۆدکردن و کۆدشکاندنی شێوازی هێڵی پاکێتی DNS

کتێبخانەی کۆدکردن و کۆدشکاندنی پاکێتی DNS بۆ ژینگەی `no_std`، کە پشت بە `alloc` دەبەستێت و هیچ پشتبەستنێکی بە `serde` یان ڕێکلامەکان نییە. پاڵنەری سەری پاکێت، بەشی پرسیار، تۆمارەکانی سەرچاوە، پەستاندنی ناوی دامەین، دابەشکردنی دەقی زۆر درێژ و چوارچێوەی پێشگیڕی درێژی TCP دەگرێتەوە، هەروەها لە قۆناغی کۆدشکاندندا ژمارە و ئاراستەی هەڵگەڕانەوەی پۆینتەرەکانی پەستاندن بە توندی سنووردار دەکات.

## تایبەتمەندییەکان

- پشتگیری تەواو بۆ `A`، `AAAA`، `NS`، `CNAME`، `PTR`، `MX`، `TXT`، `SOA`، `SRV`، `TLSA`، `CAA`، `HINFO`، `OPT` و جۆری نەناسراوی `Raw`
- کۆدکردنی ناوی دامەین خشتەی پەستاندنی جێگیر بە قەبارەی ستەکی خۆیی هەیە و پێویستی بە هاشتەبلی هیپ نییە، هەروەها بەپێی RFC 2782 پەستاندنی ناوی دامەینی ئامانجی `SRV` قەدەغە دەکات
- کۆدشکاندنی ناوی دامەین پێویست دەکات پۆینتەرەکانی پەستاندن بە توندی بەرەو پێشەوە هەڵبگەڕێنەوە، هەڵگەڕانەوەی پێشەوە، ئاماژەکردن بە خۆ، بازنە، تێپەڕاندنی سنووری هەڵگەڕانەوە، تگەلی زۆر درێژ و ناوی تەواوی زۆر درێژ ڕەت دەکاتەوە
- `TXT`ـی زۆر درێژ بە شێوەی خۆکار بەپێی سنووری درێژی پارچەی کاراکتەر دابەش و کۆد دەکرێت، لە کۆدشکاندندا بێ‌زیان یەک دەخرێتەوە و ڕاستەوخۆ پشتگیری لە تۆمارەکانی کلیلی گشتیی RSA-2048 دەکات
- `encode_with_limit` کاتێک سنوور تێدەپەڕێت، بە شێوەی خۆکار تۆماری ناتەواو بگەڕێنێتەوە، نیشانەی `TC` دابنێت و ژمارەی هەر بەشێک نوێ بکاتەوە
- `reverse_owner_key` بۆ دروستکردنی کلیلی پێچەوانەی بچووک‌نووس و `normalize_name` بۆ یەکسانکردنی ناو دابین دەکات، بۆ ئەوەی هەڵگرتنی کلیلی بەها بە ڕیزبەندی‌کراو و گەڕانەوە بۆ پێشگرەکانی وایلدکار ئاسان بێت
- `hinfo_rfc8482` بۆ یارمەتیدان لە دروستکردن و کۆدکردن و کۆدشکاندنی چوارچێوەی پێشگیڕی درێژی TCP دابین دەکات

## بەکارهێنان

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // یەکسانکردنی ناوی دامەین و دروستکردنی کلیلی پێچەوانە
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // دروستکردنی سەری پاکێتی وەڵام
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // کۆدکردنی خۆکارانەی TXTـی زۆر درێژ بە پارچە، لەگەڵ HINFOـی RFC 8482 و EDNS0 OPT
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

  // کۆدکردن، کۆدشکاندن و پێچانەوەی پاکێت بۆ چوارچێوەی TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // سنووردارکردنی درێژی پاکێت و دانانی خۆکارانەی نیشانەی TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## ڕوونکردنەوەی ڕووکارەکان

### پاکێت و چوارچێوە

- `Message::encode`: پاکێتی DNSـی تەواو کۆد دەکات و ئارایەی بایت دەگەڕێنێتەوە
- `Message::encode_with_limit`: بەپێی سنووری بایت کۆد دەکات، کاتێک سنوور تێدەپەڕێت تۆماری ئێستا بگەڕێنێتەوە، نیشانەی `TC` دابنێت و تۆمارەکانی دواتر ببڕێتەوە
- `Message::decode`: درێژی، سەلامەتی پۆینتەر، سنووری هەر بەشی تۆمار و بایتە زیادەکان دەپشکنێت، پاشان بە شێوەی `Message` کۆد دەشکێنێت
- `encode_tcp_frame`: پێشگیڕێکی دوو-بایتی بێگەردی درێژ زیاد دەکات و پاکێتی بەتاڵ یان زۆر درێژ ڕەت دەکاتەوە
- `decode_tcp_frame_len`: پێشگیڕێکی دوو-بایتی بێگەردی درێژ دەخوێنێتەوە و پێشگیڕی ناکامل یان درێژی سفر ڕەت دەکاتەوە
- `hinfo_rfc8482`: بارکردنی تۆماری `HINFO` دروست دەکات کە `CPU`ـی `RFC8482` و `OS`ـی بەتاڵە

### ناوی دامەین و دەق

- `normalize_name`: درێژی تگەلەکان و ناوی تەواو دەپشکنێت، خاڵی تاکەی کۆتایی لاببات و بگۆڕێت بۆ بچووک‌نووسی ASCII، ناوی دامەینی ڕەگ بۆ زنجیرەی بەتاڵ دەگەڕێنێتەوە
- `reverse_owner_key`: بەپێی پێچەوانەی تگەلەکان بایتە بچووک‌نووسەکانی ASCII دەردەخات و بە `\0` جیانانەوە و کۆتایی دەکات، ناوی دامەینی ڕەگ بۆ ئارایەی بایتی بەتاڵ دەگەڕێتەوە
- `encode_txt`: هەر بڕێک لە بایت بە هەر درێژییەک دابەش دەکات بە پارچەی کاراکتەری پێشگیڕی‌دار و دەینووسێتە ناو بافەر، بۆ دەرەتی بەتاڵ یەک بایتی سفر دەنووسێت
- `decode_txt`: پارچە کاراکتەرە بەردەوامەکان دەخوێنێتەوە و بێ‌زیان یەک دەخاتەوە بۆ ئارایەی بایت

### نەگۆڕ و جۆرەکان

- نەگۆڕەکانی پرۆتۆکۆل: `HEADER_LEN`، `EDNS_UDP_MAX`، `MAX_LABEL_LEN`، `MAX_NAME_LEN`، `MAX_PTR_JUMP`، `CLASS_IN` و نیشانەکانی سەری پاکێت `FLAG_*`
- جۆرە ڕیزبەندییەکان: `QType`، `RCode`، `RData`، `Error`
- پێکهاتەکان: `Header`، `Question`، `ResourceRecord`، `EdnsOpt`، `Message`
