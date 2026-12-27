# DNS خەۋەرنامىسىنىڭ سىزىق فورماتىنى كودلاش ۋە دېكودلاش

`no_std` مۇھىتى ئۈچۈن DNS خەۋەرنامىسىنى كودلاش ۋە دېكودلاش كۇتۇپخانىسى؛ `alloc` غا تايىنىدۇ، `serde` ۋە رېگۇляр بېكىتمىگە تايانمايدۇ. خەۋەرنامە باشلىقى، سوئال قىسمى، بايلىق خاتىرىسى، دومېن نامى سىقىش، ئۇزۇن تېكىستنى بۆلۈش ۋە TCP ئۇزۇنلۇق ئالدىقى قوشۇمچىسىنى قاپلايدۇ؛ دېكودلاش باسقۇچىدا سىقىش كۆرسەتكۈچىنىڭ سەكرەش سانى ۋە يۆنىلىشىنى قاتتىق چەكلەيدۇ.

## ئالاھىدىلىكلەر

- `A`、`AAAA`、`NS`、`CNAME`、`PTR`、`MX`、`TXT`、`SOA`、`SRV`、`TLSA`、`CAA`、`HINFO`、`OPT` ۋە نامەلۇم تىپ `Raw` نى تولۇق قوللايدۇ
- دومېن نامى كودلاشتا مۇقىم يىغما سىغىملىق سىقىش جەدۋىلى ئىچكى قۇرۇلغان بولۇپ، يىغما ھېسابات جەدۋىلىگە موھتاج ئەمەس؛ RFC 2782 بويىچە `SRV` نىڭ نىشان دومېن نامىدا سىقىش توسۇلغان
- دومېن نامى دېكودلاشتا سىقىش كۆرسەتكۈچىنىڭ قاتتىق ئالدىغا قاراپ كۆرسىتىشى زۆرۈر قىلىنىدۇ؛ ئالدىغا سەكرەش، ئۆزىگە ئىستىناد قىلىش، ھالقا، چەكتىن ئاشقان سەكرەش سانى، ئۇزۇن بەلگە ۋە ئۇزۇن پۈتۈن نام رەت قىلىنىدۇ
- ئۇزۇن `TXT` ئاپتوماتىك ھالدا بەلگە بۆلىكىنىڭ ئەڭ يۇقىرى چەكى بويىچە بۆلۈنۈپ كودلىنىدۇ، دېكودلاشتا زىيانسىز بىرلەشتۈرۈلىدۇ؛ بىۋاسىتە RSA-2048 ئاشكارا ئاچقۇچ خىلدىكى خاتىرىلەرنى قوللايدۇ
- `encode_with_limit` چەككە يەتكەندە تولۇق ھاسىل بولمىغان خاتىرىنى ئاپتوماتىك قايتۇرۇپ، `TC` بەلگىسىنى قويۇپ، ھەر بىر بۆلەكنىڭ سانىنى يېڭىلايدۇ
- تەمىنلىنىدىغان `reverse_owner_key` تەتۈر كىچىك ھەرپ ئاچقۇچ ۋە `normalize_name` نورماللاشتۇرۇش فۇنكسىيەسى، تەرتىپلىك ئاچقۇچ-قىممەت ساقلاش ۋە ئومۇملاشتۇرۇلغان بەلگە ئالدىنقى قىسىمغا قايتىش ئۈچۈن قولايلىق
- تەمىنلىنىدىغان `hinfo_rfc8482` يارдамچى قۇرۇلۇش ۋە TCP ئۇزۇنلۇق ئالدىنقى قىسىم رامكىسى كودلاش/دېكودلاش

## ئىشلىتىش

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // دومېن نورماللاشتۇرۇش ۋە تەتۈر ئ
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // جاۋاب خەۋىر بېشىنى قۇرۇش
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // ئوتتۇرىدىن ئۇزۇن TXT نى ئاپتوماتىك پارچە-پارچە كودلاش، RFC 8482 HINFO ۋە EDNS0 OPT نى قوشۇپ بېرىش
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

  // كودلاش-دېكودلاش ۋە TCP چوڭقۇر ئوراش
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // خەۋەر ئۇزۇنلۇقىنى چەكلەش ۋە TC نى ئاپتوماتىك قۇيۇش
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## ئۇلىنىش نۇقتىسى چۈشەندۈرۈشى

### خەۋەر ۋە چوڭقۇر

- `Message::encode`：تولۇق DNS خەۋىرىنى كودلاپ بەيت ئارىلاشمىسى قايتۇرۇش
- `Message::encode_with_limit`：بەيت ئۇزۇنلۇق چەكلىكى بويىچە كودلاش، چەكتىن ئېتىلىشتە ھازىرقى يازغۇچنى قايتۇرۇپ `TC` نى قۇيۇش ۋە كېيىنكى يازغۇچلارنى كېسىۋېتىش
- `Message::decode`：ئۇزۇنلۇق، كۆرسەتكۈچ بىخەتەرلىكى، ھەر بىر پارچە يازغۇچ چېگرانى ۋە ئاخىرقى بەيلەرنى تەكشۈرۈپ `Message` غا دېكودلاش
- `encode_tcp_frame`：ئىككى بەيت چوڭ ئۇچ ئۇزۇنلۇق ئالدىنى قوشۇش، بوش ۋە ئوتتۇرىدىن ئۇزۇن خەۋەرنى رەت قىلىش
- `decode_tcp_frame_len`：ئىككى بەيت چوڭ ئۇچ ئۇزۇنلۇق ئالدىنى ئوقۇش، كېسىلگەن ئالدى ۋە نۆل ئۇزۇنلۇقنى رەت قىلىش
- `hinfo_rfc8482`：`CPU` قىممىتى `RFC8482`، `OS` بوش بولغان `HINFO` يازغۇچ يۈكىنى قۇرۇش

### دومەين نامى ۋە ماتەن

- `normalize_name`：ئىسىم پارچىسى ۋە تولۇق نامنىڭ ئۇزۇنلۇقىنى تەكشۈرۈش، بىرلا ئاخىرقى نۇقتىنى ئېلىۋېتىپ ASCII كىچىك ھەرپكە ئايلاندۇرۇش، يىلتىز دومەين ئۈچۈن بوش سىزىق قايتۇرۇش
- `reverse_owner_key`：ئىسىم پارچىلىرىنى تەتۈر تەرتىپ بويىچە ASCII كىچىك ھەرپلىك بەيلەردە چىقىرىپ `\0` بىلەن ئايرىپ ئاخىرىلاش، يىلتىز دومەين ئۈچۈن بوش بەت ئارىلاشمىسى قايتۇرۇش
- `encode_txt`：ھەر قانداق ئۇزۇنلۇقتىكى بەيت بۆلاڭكىسىنى بىر نەچچە ئۇزۇنلۇق ئالدىلىق ھەرپ پارچىسىغا بۆلۈپ بۇپېرغا يېزىش، بوش كىرگۈزۈلمە ئۈچۈن بىرلا نۆل بەت يېزىلىدۇ
- `decode_txt`：ۋاسىتەسىز ھەرپ پارچىلىرىنى ئوقۇپ بەيت ئارىلاشمىسىغا زاياسىز بىرلەشتۈرۈش

### تۇراقلىق قىممەتلەر ۋە تىپلار

- كېلىش تۇراقلىق قىممەتلىرى: `HEADER_LEN`، `EDNS_UDP_MAX`، `MAX_LABEL_LEN`، `MAX_NAME_LEN`، `MAX_PTR_JUMP`، `CLASS_IN` ۋە خەۋەر بېشى بەلگە بىتلىرى `FLAG_*`
- سانىش تىپلىرى: `QType`، `RCode`، `RData`، `Error`
- قۇرۇلمىلار: `Header`، `Question`، `ResourceRecord`، `EdnsOpt`، `Message`
