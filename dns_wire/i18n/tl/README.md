# Pag-encode at pag-decode ng wire format ng DNS message

Isang library para sa pag-encode at pag-decode ng DNS message sa `no_std` na environment, na umaasa sa `alloc` at hindi sa `serde` o regular expressions. Sakop nito ang message header, question section, resource record, domain name compression, paghahati ng sobrang habang teksto, at TCP length-prefix frame, at mahigpit na nililimitahan ang bilang at direksyon ng mga compression pointer jump sa yugto ng pag-decode.

## Mga feature

- Buong suporta para sa `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT`, at hindi kilalang `Raw` na uri
- May built-in na fixed-stack-capacity compression table para sa domain name encoding, kaya hindi kailangan ng heap-based hash table; alinsunod sa RFC 2782, ipinagbabawal ang compression sa target domain name ng `SRV`
- Pinipilit ng domain name decoding na ang mga compression pointer ay mahigpit na tumuro nang pasulong (strictly forward); tinatanggihan nito ang mga backward jump, self-reference, loop, labis na jump count, sobrang habang label, at sobrang habang buong pangalan
- Awtomatikong hinahati at ini-encode ang sobrang habang `TXT` ayon sa maximum na laki ng character segment; sa pag-decode, pinagsasama ang mga segment nang walang pagkawala, na direktang sumusuporta sa mga record na tulad ng RSA-2048 public key
- Kapag lumampas sa limitasyon, awtomatikong ibinabalik ng `encode_with_limit` ang hindi pa kumpletong record, itinakda ang `TC` flag, at ina-update ang bilang ng bawat section
- Nagbibigay ng `reverse_owner_key` para sa pabalik na lowercase key at `normalize_name` para sa normalization, na nagpapadali sa nakaayos na key-value storage at fallback sa wildcard prefix
- Nagbibigay ng `hinfo_rfc8482` para sa tulong sa pagbuo at para sa pag-encode at pag-decode ng TCP length-prefix frame

## Paggamit

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalization ng domain name at pagbuo ng pabalik na key
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Pagbuo ng response message header
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Awtomatikong paghahati at pag-encode ng sobrang habang TXT, kasama ang RFC 8482 HINFO at EDNS0 OPT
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

  // Pag-encode, pag-decode, at pag-frame sa TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Paglilimita sa haba ng message at awtomatikong pagtatakda ng TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Paliwanag sa interface

### Mga message at frame

- `Message::encode`: Ini-encode ang kumpletong DNS message at nagbabalik ng byte array
- `Message::encode_with_limit`: Nag-e-encode ayon sa byte limit; kapag lumampas, ibinabalik ang kasalukuyang record, itinakda ang `TC`, at pinuputol ang mga sumunod na record
- `Message::decode`: Nagde-decode bilang `Message` matapos i-validate ang haba, seguridad ng pointer, mga hangganan ng bawat record, at mga natitirang trailing byte
- `encode_tcp_frame`: Nagdaragdag ng two-byte big-endian length prefix at tinatanggihan ang mga walang laman o sobrang habang message
- `decode_tcp_frame_len`: Nagbabasa ng two-byte big-endian length prefix at tinatanggihan ang putol na prefix o zero-length message
- `hinfo_rfc8482`: Bumubuo ng payload ng `HINFO` record na may `CPU` na `RFC8482` at walang laman na `OS`

### Mga domain name at teksto

- `normalize_name`: Nagva-validate ng haba ng label at buong pangalan, inaalis ang iisang trailing dot, at ginagawang ASCII lowercase; ang root domain ay nagbabalik ng empty string
- `reverse_owner_key`: Naglalabas ng ASCII lowercase bytes ng mga label nang pabalik, na pinaghihiwalay at tinatapos ng `\0`; ang root domain ay nagbabalik ng empty byte array
- `encode_txt`: Hinahati ang anumang habang byte slice sa maraming character segment na may length prefix at isinusulat sa buffer; ang walang laman na input ay nagsusulat ng isang zero byte
- `decode_txt`: Nagbabasa ng magkakasunod na character segment at pinagsasama ang mga ito nang walang pagkawala upang maging byte array

### Mga constant at uri

- Mga protocol constant: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN`, at mga flag sa message header na `FLAG_*`
- Mga enum: `QType`, `RCode`, `RData`, `Error`
- Mga struct: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
