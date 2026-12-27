# DNS ಪ್ಯಾಕೆಟ್ ಲೈನ್-ಫಾರ್ಮ್ಯಾಟ್ ಎನ್‌ಕೋಡಿಂಗ್ ಮತ್ತು ಡಿಕೋಡಿಂಗ್

`no_std` ಪರಿಸರಕ್ಕಾಗಿ DNS ಪ್ಯಾಕೆಟ್ ಎನ್‌ಕೋಡಿಂಗ್-ಡಿಕೋಡಿಂಗ್ ಲೈಬ್ರರಿ; `alloc` ಅನ್ನು ಅವಲಂಬಿಸುತ್ತದೆ, `serde` ಮತ್ತು ರೆಗ್ಯುಲರ್ ಎಕ್ಸ್‌ಪ್ರೆಷನ್‌ಗಳನ್ನು ಅವಲಂಬಿಸುವುದಿಲ್ಲ. ಮೆಸೇಜ್ ಹೆಡರ್, ಪ್ರಶ್ನೆ ಭಾಗ, ರಿಸೋರ್ಸ್ ರೆಕಾರ್ಡ್‌ಗಳು, ಡೊಮೇನ್ ಕಂಪ್ರೆಷನ್, ಅತಿ-ದೀರ್ಘ ಪಠ್ಯ ವಿಭಜನೆ ಮತ್ತು TCP ಉದ್ದದ ಪ್ರೀಫಿಕ್ಸ್ ಫ್ರೇಮ್‌ಗಳನ್ನು ಒಳಗೊಂಡಿದೆ; ಡಿಕೋಡಿಂಗ್ ಹಂತದಲ್ಲಿ ಕಂಪ್ರೆಷನ್ ಪಾಯಿಂಟರ್ ಜಂಪ್‌ಗಳ ಸಂಖ್ಯೆ ಮತ್ತು ದಿಕ್ಕನ್ನು ಕಟ್ಟುನಿಟ್ಟಾಗಿ ನಿಯಂತ್ರಿಸುತ್ತದೆ.

## ವೈಶಿಷ್ಟ್ಯಗಳು

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` ಮತ್ತು ಅಜ್ಞಾತ ಪ್ರಕಾರ `Raw` ಅನ್ನು ಸಂಪೂರ್ಣವಾಗಿ ಬೆಂಬಲಿಸುತ್ತದೆ
- ಡೊಮೇನ್ ಎನ್‌ಕೋಡಿಂಗ್‌ನಲ್ಲಿ ಸ್ಥಿರ ಸ್ಟ್ಯಾಕ್ ಸಾಮರ್ಥ್ಯದ ಕಂಪ್ರೆಷನ್ ಟೇಬಲ್ ಅಳವಡಿಸಲಾಗಿದೆ; ಹೀಪ್‌ನಲ್ಲಿ ಹ್ಯಾಶ್ ಟೇಬಲ್ ಅಗತ್ಯವಿಲ್ಲ, ಜೊತೆಗೆ RFC 2782 ಪ್ರಕಾರ `SRV` ಗುರಿ ಡೊಮೇನ್‌ಗಳ ಕಂಪ್ರೆಷನ್ ಅನ್ನು ನಿಷ್ಕ್ರಿಯಗೊಳಿಸುತ್ತದೆ
- ಡೊಮೇನ್ ಡಿಕೋಡಿಂಗ್‌ನಲ್ಲಿ ಕಂಪ್ರೆಷನ್ ಪಾಯಿಂಟರ್‌ಗಳು ಕಡ್ಡಾಯವಾಗಿ ಮುಂದಿನ ದಿಕ್ಕಿನಲ್ಲಿ ಸೂಚಿಸಬೇಕು; ಮುಂದಿನ ಜಂಪ್, ಸ್ವಯಂ-ಉಲ್ಲೇಖ, ಸುತ್ತು, ಮಿತಿಮೀರಿದ ಜಂಪ್ ಸಂಖ್ಯೆ, ಅತಿ-ದೀರ್ಘ ಲೇಬಲ್‌ಗಳು ಮತ್ತು ಅತಿ-ದೀರ್
- ಅತಿ ಉದ್ದದ `TXT` ಅನ್ನು ಅಕ್ಷರ ಖಂಡಗಳ ಗರಿಷ್ಠ ಮಿತಿಗೆ ಅನುಗುಣವಾಗಿ ಸ್ವಯಂಚಾಲಿತವಾಗಿ ವಿಭಜಿಸಿ ಸಂಕೇತಿಸಲಾಗುತ್ತದೆ; ಡಿಕೋಡ್ ಮಾಡುವಾಗ ಯಾವುದೇ ನಷ್ಟವಿಲ್ಲದೆ ಜೋಡಿಸಲಾಗುತ್ತದೆ ಮತ್ತು RSA-2048 ಸಾರ್ವಜನಿಕ ಕೀಲಿ ವರ್ಗದ ರೆಕಾರ್ಡ್‌ಗಳನ್ನು ನೇರವಾಗಿ ಬೆಂಬಲಿಸುತ್ತದೆ
- `encode_with_limit` ಗರಿಷ್ಠ ಮಿತಿ ದಾಟಿದಾಗ ಅಪೂರ್ಣ ರೆಕಾರ್ಡ್‌ಗಳನ್ನು ಸ್ವಯಂಚಾಲಿತವಾಗಿ ಹಿಮ್ಮೆಟ್ಟಿಸಿ, `TC` ಫ್ಲ್ಯಾಗ್ ಅನ್ನು ಸೆಟ್ ಮಾಡಿ ಪ್ರತಿ ಖಂಡದ ಎಣಿಕೆಯನ್ನು ನವೀಕರಿಸುತ್ತದೆ
- `reverse_owner_key` ಹಿಮ್ಮುಖ ಸಣ್ಣ ಅಕ್ಷರ ಕೀಲಿ ಮತ್ತು `normalize_name` ಸಾಮಾನ್ಯೀಕರಣ ಕಾರ್ಯಗಳನ್ನು ಒದಗಿಸುತ್ತದೆ; ಕ್ರಮಬದ್ಧ ಕೀಲಿ-ಮೌಲ್ಯ ಸಂಗ್ರಹಣ
- `hinfo_rfc8482` ಸಹಾಯಕ ನಿರ್ಮಾಣ ಮತ್ತು TCP ಉದ್ದ-ಪ್ರತ್ಯೆಕ ಚೌಕಟ್ಟು ಕೋಡಿಂಗ್/ಡಿಕೋಡಿಂಗ್ ಒದಗಿಸುತ್ತದೆ

## ಬಳಕೆ

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // ಡೊಮೇನ್ ಹೆಸರು ಸಾಮಾನ್ಯೀಕರಣ ಮತ್ತು ವಿಪರೀತ ಕ್ರಮದ ಕೀ ಉತ್ಪಾದನೆ
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // ಪ್ರತಿಕ್ರಿಯೆ ಸಂದೇಶದ ಶಿರೋಪಠ್ಯ ನಿರ್ಮಿಸಿ
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // ಅತಿ-ಉದ್ದ TXT ಗೆ ಸ್ವಯಂಚಾಲಿತ ವಿಭಾಜನ ಕೋಡಿಂಗ್, RFC 8482 HINFO ಮತ್ತು EDNS0 OPT ಸೇರಿಸಲಾಗಿದೆ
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

  // ಕೋಡಿಂಗ್/ಡಿಕೋಡಿಂಗ್ ಮತ್ತು TCP ಚೌಕಟ್ಟು ಆವರಣ
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // ಸಂದೇಶ ಉದ್ದವನ್ನು ಮಿತಿಪಡಿಸಿ ಮತ್ತು TC ಬಿಟ್ ಅನ್ನು ಸ್ವಯಂಚಾಲಿತವಾಗಿ ಸೆಟ್ ಮಾಡಿ
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## ಇಂಟರ್‌ಫೇಸ್ ವಿವರಣೆ

### ಸಂದೇಶಗಳು ಮತ್ತು ಚೌಕಟ್ಟುಗಳು

- `Message::encode`: ಪೂರ್ಣ DNS ಸಂದೇಶವನ್ನು ಕೋಡ್ ಮಾಡಿ ಬೈಟ್ ಅನುಕ್ರಮ ಹಿಂತಿರುಗಿಸಿ
- `Message::encode_with_limit`: ಬೈಟ್ ಮಿತಿಯ ಪ್ರಕಾರ ಕೋಡ್ ಮಾಡಿ, ಮೀರಿದಾಗ ಪ್ರಸ್ತುತ ರೆಕಾರ್ಡ್‌ನನ್ನು ಮರಳಿಸಿ, `TC` ನಿಗದಿಪಟ್ಟಿ, ಪೊರೆಯ ರೆಕಾರ್ಡ್‌ಗಳನ್ನು ಕಡಿತಗೊಳಿಸಿ
- `Message::decode`: ಉದ್ದ, ಪಾಯಿಂಟರ್ ಸುರಕ್ಷತೆ, ಪ್ರತಿ ವಿಭಾಗದ ರೆಕಾರ್ಡ್ ಮಿತಿಗಳು ಮತ್ತು ಉಳಿದ ಬೈಟ್‌ಗಳನ್ನು ಪರಿಶೀಲಿಸಿದ ನಂತರ `Message` ಆಗಿ ಡಿಕೋಡ್ ಮಾಡಿ
- `encode_tcp_frame`: ಎರಡು ಬೈಟ್ ಬಿಗ್-ಎಂಡಿಯನ್ ಉದ್ದ-ಪ್ರತ್ಯೆಕ ಸೇರಿಸಿ, ಖಾಲಿ ಮತ್ತು ಅತಿ-ಉದ್ದ ಸಂದೇಶಗಳನ್ನು ತಿರಸ್ಕರಿಸಿ
- `decode_tcp_frame_len`: ಎರಡು ಬೈಟ್ ಬಿಗ್-ಎಂಡಿಯನ್ ಉದ್ದ-ಪ್ರತ್ಯೆಕವನ್ನು ಓದಿ, ಕಡಿತಗೊಂಡ ಪ್ರತ್ಯೆಕ ಮತ್ತು ಶೂನ್ಯ ಉದ್ದವನ್ನು ತಿರಸ್ಕರಿಸಿ
- `hinfo_rfc8482`: `CPU` ಗೆ `RFC8482`, `OS` ಗೆ ಖಾಲಿ ಇರುವಂತಹ `HINFO` ರೆಕಾರ್ಡ್ ಪೇಲೋಡ್ ನಿರ್ಮಿಸಿ

### ಡೊಮೇನ್ ಹೆಸರುಗಳು ಮತ್ತು ಪಠ್ಯ

- `normalize_name`: ಲೇಬಲ್ ಮತ್ತು ಪೂರ್ಣ ಹೆಸರಿನ ಉದ್ದ ಪರಿಶೀಲಿಸಿ, ಒಂದೇ ಕೊನೆಯ ಬಿಂದುವನ್ನು ತೆಗೆದು ASCII ಕೆಳಹಂತಕ್ಕೆ ಪರಿವರ್ತಿಸಿ, ಮೂಲ ಡೊಮೇನ್‌ಗೆ ಖಾಲಿ ಸರಪಳಿ ಹಿಂತಿರುಗಿಸಿ
- `reverse_owner_key`: ಲೇಬಲ್ ವಿಪರೀತ ಕ್ರಮದಲ್ಲಿ ASCII ಕೆಳಹಂತದ ಬೈಟ್‌ಗಳನ್ನು ಒದಗಿಸಿ, `\0` ನಿಂದ ವಿಭಜಿಸಿ ಮತ್ತು ಅಂತ್ಯಗೊಳಿಸಿ, ಮೂಲ ಡೊಮೇನ್‌ಗೆ ಖಾಲಿ ಬೈಟ್ ಅನುಕ್ರಮ ಹಿಂತಿರುಗಿಸಿ
- `encode_txt`: ಯಾವುದೇ ಉದ್ದದ ಬೈಟ್ ಸ್ಲೈಸ್ ಅನ್ನು ಬಹು ಉದ್ದ-ಪ್ರತ್ಯೆಕ ಅಕ್ಷರ ಘಟಕಗಳಾಗಿ ವಿಭಜಿಸಿ ಬಫರ್‌ಗೆ ಬರೆಯಿರಿ, ಖಾಲಿ ಒಳಹಾಕಿಕೆಗೆ ಒಂದೇ ಶೂನ್ಯ ಬೈಟ್ ಬರೆಯಲಾಗುತ್ತದೆ
- `decode_txt`: ನಿರಂತರ ಅಕ್ಷರ ಘಟಕಗಳನ್ನು ಓದಿ ಮತ್ತು ನಷ್ಟರಹಿತವಾಗಿ ಬೈಟ್ ಅನುಕ್ರಮವಾಗಿ ಸಂಯೋಜಿಸಿ

### ಸ್ಥಿರಾಂಕಗಳು ಮತ್ತು ಪ್ರಕಾರಗಳು

- ಪ್ರೋಟೋಕಾಲ್ ಸ್ಥಿರಾಂಕಗಳು: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` ಹಾಗೂ ಸಂದೇಶ ಶಿರೋಪಠ್ಯ ಫ್ಲಾಗ್ ಬಿಟ್‌ಗಳು `FLAG_*`
- ಎನುಮ್ ಪ್ರಕಾರಗಳು: `QType`, `RCode`, `RData`, `Error`
- ಸ್ಟ್ರಕ್ಟ್‌ಗಳು: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
