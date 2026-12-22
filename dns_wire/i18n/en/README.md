# DNS Wire-Format Message Encoding and Decoding

A DNS message encoding/decoding library for `no_std` environments, depending on `alloc` and not on `serde` or regular expressions. It covers message headers, question sections, resource records, domain name compression, splitting of oversized text, and TCP length-prefixed framing, and strictly limits compression pointer hop counts and direction during decoding.

## Features

- Full support for `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT`, and the unknown type `Raw`
- Domain name encoding includes a built-in compression table with fixed stack capacity, requiring no heap hash table, and disables compression for `SRV` target domain names per RFC 2782
- Domain name decoding enforces strictly backward-pointing compression pointers, rejecting forward jumps, self-references, loops, excessive hop counts, overly long labels, and overly long full names
- Oversized `TXT` is automatically split and encoded within the character-string segment limit and losslessly reassembled during decoding, directly supporting records such as RSA-2048 public keys
- `encode_with_limit` automatically rolls back incomplete records when the limit is exceeded, sets the `TC` flag, and updates section counts
- Provides the `reverse_owner_key` reverse-order lowercase key and the `normalize_name` normalization function, facilitating ordered key-value storage and wildcard prefix fallback
- Provides the `hinfo_rfc8482` helper constructor and TCP length-prefixed frame encoding/decoding

## Usage

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Domain name normalization and reverse-order key generation
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Construct response message header
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Automatically segment oversized TXT encoding, with RFC 8482 HINFO and EDNS0 OPT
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

  // Encoding/decoding and TCP frame encapsulation
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Limit message length and automatically set TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## API Description

### Messages and Frames

- `Message::encode`: Encodes a complete DNS message and returns a byte array
- `Message::encode_with_limit`: Encodes within a byte limit; on overflow, rolls back the current record, sets the `TC` flag, and truncates subsequent records
- `Message::decode`: Decodes into a `Message` after validating length, pointer safety, per-section record boundaries, and trailing bytes
- `encode_tcp_frame`: Prepends a two-byte big-endian length prefix; rejects empty or oversized messages
- `decode_tcp_frame_len`: Reads a two-byte big-endian length prefix; rejects truncated prefixes and zero length
- `hinfo_rfc8482`: Constructs an `HINFO` record payload with `CPU` set to `RFC8482` and `OS` empty

### Domain Names and Text

- `normalize_name`: Validates label and full-name lengths, strips a single trailing dot, and converts to ASCII lowercase; returns an empty string for the root name
- `reverse_owner_key`: Outputs ASCII lowercase bytes in reverse label order, separated and terminated by `\0`; returns an empty byte array for the root name
- `encode_txt`: Splits an arbitrary-length byte slice into multiple length-prefixed character segments and writes them to the buffer; empty input writes a single zero byte
- `decode_txt`: Reads consecutive character segments and losslessly concatenates them into a byte array

### Constants and Types

- Protocol constants: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN`, and message-header flag bits `FLAG_*`
- Enum types: `QType`, `RCode`, `RData`, `Error`
- Structs: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
