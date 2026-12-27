# DNS ਸੰਦੇਸ਼ ਲਾਈਨ-ਫਾਰਮੈਟ ਐਨਕੋਡਿੰਗ ਅਤੇ ਡੀਕੋਡਿੰਗ

`no_std` ਵਾਤਾਵਰਣ ਲਈ DNS ਸੰਦੇਸ਼ ਐਨਕੋਡਿੰਗ-ਡੀਕੋਡਿੰਗ ਲਾਇਬ੍ਰੇਰੀ, ਜੋ `alloc` ਉੱਤੇ ਨਿਰਭਰ ਕਰਦੀ ਹੈ ਪਰ `serde` ਅਤੇ ਰੈਗੂਲਰ ਐਕਸਪ੍ਰੈਸ਼ਨਾਂ ਉੱਤੇ ਨਹੀਂ। ਇਹ ਮੈਸੇਜ ਹੈਡਰ, ਪ੍ਰਸ਼ਨ ਖੰਡ, ਰਿਸੋਰਸ ਰਿਕਾਰਡ, ਡੋਮੇਨ ਨਾਮ ਕੰਪ੍ਰੈਸ਼ਨ, ਬਹੁਤ ਲੰਮੇ ਟੈਕਸਟ ਦੇ ਖੰਡਾਂ ਅਤੇ TCP ਲੰਬਾਈ-ਪ੍ਰੀਫਿਕਸ ਫ੍ਰੇਮਾਂ ਨੂੰ ਸੰਭਾਲਦੀ ਹੈ, ਅਤੇ ਡੀਕੋਡਿੰਗ ਦੌਰਾਨ ਕੰਪ੍ਰੈਸ਼ਨ ਪੁਆਇੰਟਰਾਂ ਦੇ ਕੂਦਾਂ ਦੀ ਗਿਣਤੀ ਅਤੇ ਦਿਸ਼ਾ ਨੂੰ ਸਖ਼ਤੀ ਨਾਲ ਸੀਮਿਤ ਕਰਦੀ ਹੈ।

## ਵਿਸ਼ੇਸ਼ਤਾਵਾਂ

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` ਅਤੇ ਅਣਜਾਣ ਕਿਸਮ `Raw` ਦਾ ਪੂਰਾ ਸਮਰਥਨ
- ਡੋਮੇਨ ਨਾਮ ਐਨਕੋਡਿੰਗ ਵਿੱਚ ਸਥਿਰ ਸਟੈਕ-ਆਧਾਰਿਤ ਕੰਪ੍ਰੈਸ਼ਨ ਤਾਲਿਕਾ ਅੰਦਰੂਨੀ ਤੌਰ 'ਤੇ ਸ਼ਾਮਲ ਹੈ, ਇਸ ਲਈ ਹੀਪ ਉੱਤੇ ਹੈਸ਼ ਤਾਲਿਕਾ ਦੀ ਲੋੜ ਨਹੀਂ; ਨਾਲ ਹੀ RFC 2782 ਅਨੁਸਾਰ `SRV` ਦੇ ਟਾਰਗੇਟ ਡੋਮੇਨ ਨਾਮਾਂ ਲਈ ਕੰਪ੍ਰੈਸ਼ਨ ਨੂੰ ਅਕਾਰਗ੍ਰਿਹਿਤ ਕੀਤਾ ਜਾਂਦਾ ਹੈ
- ਡੋਮੇਨ ਨਾਮ ਡੀਕੋਡਿੰਗ ਵਿੱਚ ਕੰਪ੍ਰੈਸ਼ਨ ਪੁਆਇੰਟਰਾਂ ਲਈ ਸਖ਼ਤੀ ਨਾਲ ਪਿੱਛੇ ਵੱਲ ਸੰਕੇਤ ਲਾਜ਼ਮੀ ਹੈ; ਅੱਗੇ ਵੱਲ ਕੂਦ, ਆਪ-ਸੰਕੇਤ, ਲੂਪ, ਹੱਦ ਤੋਂ ਵੱਧ ਕੂਦ, ਬਹੁਤ ਲੰਮੇ ਲੇਬਲ ਅਤੇ ਬਹੁਤ ਲੰਮੇ ਪੂਰੇ ਨਾਮਾਂ ਨੂੰ ਨਕਾਰਿਆ ਜਾਂਦਾ ਹੈ
- ਬਹੁਤ ਲੰਮੇ `TXT` ਆਪਣੇ ਆਪ ਅੱਖਰ-ਖੰਡਾਂ ਦੀ ਅਧਿਕਤਮ ਲੰਬਾਈ ਅਨੁਸਾਰ ਵੰਡੇ ਜਾਂਦੇ ਹਨ; ਡੀਕੋਡਿੰਗ ਵੇਲੇ ਬਿਨਾਂ ਕੋਈ ਡਾਟਾ ਗੁਆਏ ਮੁੜ ਜੋੜੇ ਜਾਂਦੇ ਹਨ, ਜੋ ਸਿੱਧੇ RSA-2048 ਪਬਲਿਕ-ਕੀ ਰਿਕਾਰਡਾਂ ਦਾ ਸਮਰਥਨ ਕਰਦਾ ਹੈ
- `encode_with_limit` ਹੱਦ ਪਾਰ ਹੋਣ 'ਤੇ ਅਧੂਰੇ ਰਿਕਾਰਡ ਨੂੰ ਆਪਣੇ ਆਪ ਵਾਪਸ ਲੈਂਦਾ ਹੈ, `TC` ਫਲੈਗ ਸੈੱਟ ਕਰਦਾ ਹੈ ਅਤੇ ਹਰ ਖੰਡ ਦੀ ਗਿਣਤੀ ਅਪਡੇਟ ਕਰਦਾ ਹੈ
- `reverse_owner_key` ਰਿਵਰਸ-ਕ੍ਰਮ ਵਾਲੀ ਛੋਟੇ-ਅੱਖਰਾਂ ਵਾਲੀ ਕੁੰਜੀ ਅਤੇ `normalize_name` ਨਾਰਮਲਾਈਜ਼ੇਸ਼ਨ ਫੰਕਸ਼ਨ ਪ੍ਰਦਾਨ ਕਰਦਾ ਹੈ, ਜਿਸ ਨਾਲ ਕ੍ਰਮਬੱਧ ਕੁੰਜੀ-ਮੁੱਲ ਸਟੋਰੇਜ ਅਤੇ ਵਾਈਲਡਕਾਰਡ ਪ੍ਰੀਫਿਕਸ ਰਿਟਰਨ-ਬੈਕ ਸੁਵਿਧਾਜਨਕ ਹੋ ਜਾਂਦਾ ਹੈ
- `hinfo_rfc8482` ਸਹਾਇਕ ਨਿਰਮਾਣ ਅਤੇ TCP ਲੰਬਾਈ-ਪ੍ਰੀਫਿਕਸ ਫ੍ਰੇਮਾਂ ਦੀ ਐਨਕੋਡਿੰਗ-ਡੀਕੋਡਿੰਗ ਪ੍ਰਦਾਨ ਕਰਦਾ ਹੈ

## ਵਰਤੋਂ

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // ਡੋਮੇਨ ਨਾਮ ਨਾਰਮਲਾਈਜ਼ੇਸ਼ਨ ਅਤੇ ਰਿਵਰਸ-ਕ੍ਰਮ ਵਾਲੀ ਕੁੰਜੀ ਨਿਰਮਾਣ
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // ਰਿਸਪਾਂਸ ਮੈਸੇਜ ਹੈਡਰ ਨਿਰਮਾਣ
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // ਬਹੁਤ ਲੰਮੇ TXT ਦੀ ਆਪਣੇ ਆਪ ਖੰਡਬੱਧ ਐਨਕੋਡਿੰਗ, RFC 8482 HINFO ਅਤੇ EDNS0 OPT ਸਮੇਤ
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

  // ਐਨਕੋਡਿੰਗ-ਡੀਕੋਡਿੰਗ ਅਤੇ TCP ਫ੍ਰੇਮ ਫੈਂਕਿੰਗ
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // ਸੰਦੇਸ਼ ਦੀ ਲੰਬਾਈ ਸੀਮਿਤ ਕਰਨਾ ਅਤੇ `TC` ਆਪਣੇ ਆਪ ਸੈੱਟ ਕਰਨਾ
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## ਇੰਟਰਫੇਸ ਵੇਰਵਾ

### ਸੰਦੇਸ਼ ਅਤੇ ਫ੍ਰੇਮ

- `Message::encode`：ਪੂਰਾ DNS ਸੰਦੇਸ਼ ਐਨਕੋਡ ਕਰਕੇ ਬਾਈਟ ਐਰੇ ਵਾਪਸ ਕਰਦਾ ਹੈ
- `Message::encode_with_limit`：ਬਾਈਟ ਹੱਦ ਅਨੁਸਾਰ ਐਨਕੋਡ ਕਰਦਾ ਹੈ; ਹੱਦ ਪਾਰ ਹੋਣ 'ਤੇ ਮੌਜੂਦਾ ਰਿਕਾਰਡ ਨੂੰ ਵਾਪਸ ਲੈਂਦਾ ਹੈ, `TC` ਸੈੱਟ ਕਰਦਾ ਹੈ ਅਤੇ ਅਗਲੇ ਰਿਕਾਰਡਾਂ ਨੂੰ ਕੱਟ ਦਿੰਦਾ ਹੈ
- `Message::decode`：ਲੰਬਾਈ, ਪੁਆਇੰਟਰ ਸੁਰੱਖਿਆ, ਹਰ ਖੰਡ ਦੇ ਰਿਕਾਰਡ-ਸੀਮਾਵਾਂ ਅਤੇ ਅੰਤ ਵਿੱਚ ਮੌਜੂਦ ਬਾਈਟਾਂ ਦੀ ਜਾਂਚ ਕਰਕੇ `Message` ਵਿੱਚ ਡੀਕੋਡ ਕਰਦਾ ਹੈ
- `encode_tcp_frame`：ਦੋ-ਬਾਈਟ ਬਿੱਗ-ਐਂਡੀਅਨ ਲੰਬਾਈ ਪ੍ਰੀਫਿਕਸ ਜੋੜਦਾ ਹੈ ਅਤੇ ਖਾਲੀ ਜਾਂ ਬਹੁਤ ਲੰਮੇ ਸੰਦੇਸ਼ਾਂ ਨੂੰ ਨਕਾਰਦਾ ਹੈ
- `decode_tcp_frame_len`：ਦੋ-ਬਾਈਟ ਬਿੱਗ-ਐਂਡੀਅਨ ਲੰਬਾਈ ਪ੍ਰੀਫਿਕਸ ਪੜ੍ਹਦਾ ਹੈ ਅਤੇ ਅਧੂਰੇ ਪ੍ਰੀਫਿਕਸ ਤੇ ਸਿਫ਼ਰ ਲੰਬਾਈ ਨੂੰ ਨਕਾਰਦਾ ਹੈ
- `hinfo_rfc8482`：`CPU` ਨੂੰ `RFC8482` ਅਤੇ `OS` ਨੂੰ ਖਾਲੀ ਰੱਖਦਿਆਂ `HINFO` ਰਿਕਾਰਡ ਪੇਲੋਡ ਨਿਰਮਾਣ ਕਰਦਾ ਹੈ

### ਡੋਮੇਨ ਨਾਮ ਅਤੇ ਟੈਕਸਟ

- `normalize_name`：ਲੇਬਲਾਂ ਅਤੇ ਪੂਰੇ ਨਾਮ ਦੀ ਲੰਬਾਈ ਦੀ ਜਾਂਚ ਕਰਦਾ ਹੈ, ਇੱਕੋ-ਇੱਕ ਅੰਤਿਮ ਬਿੰਦੂ ਹਟਾਉਂਦਾ ਹੈ ਅਤੇ ਨਾਮ ਨੂੰ ASCII ਛੋਟੇ-ਅੱਖਰਾਂ ਵਿੱਚ ਬਦਲਦਾ ਹੈ; ਰੂਟ ਡੋਮੇਨ ਲਈ ਖਾਲੀ ਸਟਰਿੰਗ ਵਾਪਸ ਕਰਦਾ ਹੈ
- `reverse_owner_key`：ਲੇਬਲਾਂ ਦੇ ਰਿਵਰਸ-ਕ੍ਰਮ ਵਿੱਚ ASCII ਛੋਟੇ-ਅੱਖਰਾਂ ਦੇ ਬਾਈਟ ਪ੍ਰਿੰਟ ਕਰਦਾ ਹੈ ਅਤੇ ਹਰ ਲੇਬਲ ਨੂੰ `\0` ਨਾਲ ਵੱਖ ਕਰਦਾ ਹੈ, ਨਾਲ ਹੀ ਅੰਤ ਵਿੱਚ ਵੀ `\0` ਜੋੜਦਾ ਹੈ; ਰੂਟ ਡੋਮੇਨ ਲਈ ਖਾਲੀ ਬਾਈਟ ਐਰੇ ਵਾਪਸ ਕਰਦਾ ਹੈ
- `encode_txt`：ਕਿਸੇ ਵੀ ਲੰਬਾਈ ਦੇ ਬਾਈਟ ਸਲਾਈਸ ਨੂੰ ਲੰਬਾਈ-ਪ੍ਰੀਫਿਕਸ ਵਾਲੇ ਕਈ ਅੱਖਰ-ਖੰਡਾਂ ਵਿੱਚ ਵੰਡ ਕੇ ਬਫ਼ਰ ਵਿੱਚ ਲਿਖਦਾ ਹੈ; ਖਾਲੀ ਇਨਪੁੱਟ ਲਈ ਇੱਕ ਸਿਫ਼ਰ-ਬਾਈਟ ਲਿਖਦਾ ਹੈ
- `decode_txt`：ਲਗਾਤਾਰ ਅੱਖਰ-ਖੰਡਾਂ ਨੂੰ ਪੜ੍ਹ ਕੇ ਬਿਨਾਂ ਕੋਈ ਡਾਟਾ ਗੁਆਏ ਮੁੜ ਜੋੜਦਾ ਹੈ ਅਤੇ ਬਾਈਟ ਐਰੇ ਬਣਾਉਂਦਾ ਹੈ

### ਸਥਿਰਾਂਕ ਅਤੇ ਕਿਸਮਾਂ

- ਪ੍ਰੋਟੋਕੋਲ ਸਥਿਰਾਂਕ：`HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` ਅਤੇ ਮੈਸੇਜ ਹੈਡਰ ਫਲੈਗਾਂ `FLAG_*`
- ਐਨਮਰੇਸ਼ਨ ਕਿਸਮਾਂ：`QType`, `RCode`, `RData`, `Error`
- ਸਟ੍ਰਕਚਰ：`Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
