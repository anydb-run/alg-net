# DNS ପେକେଟ୍ ଲାଇନ୍ ଫର୍ମାଟ୍ ଏନ୍‌କୋଡିଂ ଓ ଡିକୋଡିଂ

`no_std` ପରିବେଶର DNS ପେକେଟ୍ ଏନ୍‌କୋଡିଂ ଓ ଡିକୋଡିଂ ଲାଇବ୍ରେରି, `alloc` ଉପରେ ନିର୍ଭରଶୀଳ, `serde` ଓ ରେଗୁଲାର୍ ଏକ୍ସପ୍ରେସନ୍ ଉପରେ ନିର୍ଭରଶୀଳ ନୁହେଁ। ମେସେଜ୍ ହେଡର୍, ପ୍ରଶ୍ନ ଖଣ୍ଡ, ରିସୋର୍ସ ରେକର୍ଡ, ଡୋମେନ୍ ନାମ କମ୍ପ୍ରେସନ୍, ଅତିଦୀର୍ଘ ଟେକ୍ସଟ୍ ସେଗମେଣ୍ଟେସନ୍ ଓ TCP ଲମ୍ବ-ପ୍ରିଫିକ୍ସ ଫ୍ରେମ୍‌କୁ ସମାବେଶ କରେ, ଏବଂ ଡିକୋଡିଂ ଧାପରେ କମ୍ପ୍ରେସନ୍ ପଏଣ୍ଟର୍‌ର ଡେଲ୍ ସଂଖ୍ୟା ଓ ଦିଗକୁ କଠୋର ଭାବେ ସୀମିତ କରେ।

## ବୈଶିଷ୍ଟ୍ୟ

- `A`、`AAAA`、`NS`、`CNAME`、`PTR`、`MX`、`TXT`、`SOA`、`SRV`、`TLSA`、`CAA`、`HINFO`、`OPT` ଓ ଅଜଣା ଟାଇପ୍ `Raw` ପାଇଁ ସମ୍ପୂର୍ଣ୍ଣ ସମର୍ଥନ
- ଡୋମେନ୍ ନାମ ଏନ୍‌କୋଡିଂରେ ଫିକ୍ସ୍ଡ-ଷ୍ଟାକ୍ କ୍ଷମତାବି
- ଡୋମେନ୍ ନାମ ଡିକୋଡିଂ ସମୟରେ ସଂପୀକ୍ରିତ ପଏଣ୍ଟର କଡାକଡ଼ି ଭାବରେ କେବଳ ଅଗ୍ର ଦିଗରେ ପଛକୁ ଦର୍ଶାଇପାରିବ; ଅଗ୍ର ଅବମୁଖ୍ୟତା, ସ୍ୱ-ଆଧାରଣ, ଚକ୍ରୀୟତା, ସର୍ବାଧିକ ପ୍ରୟୋଗ ସୀମା ଅତିକ୍ରମ, ଅତ୍ୟଧିକ ଦୈର୍ଘ୍ୟ ଲେବଲ୍ ଓ ଅତ୍ୟଧିକ ଦୈର୍ଘ୍ୟ ପୂର୍ଣ୍ଣ ନାମକୁ ପ୍ରତ୍ୟାଖ୍ୟାନ କରାଯାଏ
- ଅତ୍ୟଧିକ ଦୈର୍ଘ୍ୟର `TXT` ସ୍ୱୟଂଚାଳିତ ଭାବରେ ଅକ୍ଷର ଅଂଶର ସର୍ବାଧିକ ସୀମା ଅନୁସାରେ ବିଭକ୍ତ କରି କୋଡ଼ିଂ କରାଯାଏ, ଡିକୋଡିଂ ସମୟରେ ସୁବିଧାହୀନ ସଂଯୋଜନ, ସିଧାସଳଖ RSA-2048 ସାଧାରଣ କୁଙ୍କ ପ୍ରକାର ରେକର୍ଡକୁ ସମର୍ଥନ କରେ
- `encode_with_limit` ସର୍ବାଧିକ ସୀମା ଅତିକ୍ରମରେ ଅସମ୍ପୂର୍ଣ୍ଣ ରେକର୍ଡକୁ ସ୍ୱୟଂଚାଳିତ ଭାବରେ ପଶ୍ଚାତ୍ପାଣ କରେ, `TC` ପ୍ରତୀକ ଅବସ୍ଥା ସ୍ଥାପନ କରେ ଓ ପ୍ରତ୍ୟେକ ଅଂଶର ଗଣନା ହରାଇ କରେ
- `reverse_owner_key` ବିପରୀତ କ୍ରମ ଛୋଟ ଅକ୍ଷର କି ଓ `normalize_name` ସଂକଳ୍ପାଣକାରୀ ଫଙ୍କସନ ପ୍ରଦାନ କରାଯାଏ, ସଜ୍ଜିତ କି-ମୂଲ୍ୟ ସ୍ଥାନାନ୍ତରଣ ଓ ସାମାନ୍ୟକାରୀ ପ୍ରାରମ୍ଭିକ ପଶ୍ଚାତ୍ପାଣ ପାଇଁ ସହାୟ
- `hinfo_rfc8482` ସହାୟକ ସଂରଚନା ଓ TCP ଦୈର୍ଘ୍ୟ ପ୍ରାବେଦକ ଫ୍ରେମ୍ କୋଡ଼ିଂ-ଡିକୋଡ଼ିଂ ପ୍ରଦାନ କରାଯାଏ

## ବ୍ୟବହାର

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // ଡୋମେନ୍ ନାମ ସଂକଳ୍ପଣ ଓ ବିପରୀତ କ୍ରମ କି ଉତ୍ପାଦନ
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // ପ୍ରତ୍ୟୁତ୍ତର ବାର୍ତ୍ତା ମୁଖ୍ୟ ଅଂଶ ସଂରଚନା
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // ଅତ୍ୟଧିକ ଦୈର୍ଘ୍ୟ TXT ସ୍ୱୟଂଚାଳିତ ଭାଗ-କୋଡ଼ିଂ, RFC 8482 HINFO ଓ EDNS0 OPT ସହିତ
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

  // କୋଡ଼ିଂ-ଡିକୋଡ଼ିଂ ଓ TCP ଫ୍ରେମ୍ ବସ୍ତ୍ରୀକରଣ
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // ବାର୍ତ୍ତା ଦୈର୍ଘ୍ୟ ସୀମିତ କରି ସ୍ୱୟଂଚାଳିତ ଭାବରେ TC ପ୍ରତୀକ ଅବସ୍ଥା ସ୍ଥାପନ
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## ଇଣ୍ଟରଫେସ୍ ବର୍ଣ୍ଣନା

### ବାର୍ତ୍ତା ଓ ଫ୍ରେମ୍

- `Message::encode`：ପୂର୍ଣ୍ଣ DNS ବାର୍ତ୍ତା କୋଡ଼ିଂ କରି ବାଇଟ୍ ସମୂହ ପ୍ରତ୍ୟାହ୍ନ
- `Message::encode_with_limit`：ବାଇଟ୍ ସର୍ବାଧିକ ସୀମା ଅନୁସାରେ କୋଡ଼ିଂ, ସୀମା ଅତିକ୍ରମରେ ବର୍ତ୍ତମାନର ରେକର୍ଡ ପଶ୍ଚାତ୍ପାଣ, `TC` ପ୍ରତୀକ ଅବସ୍ଥା ସ୍ଥାପନ ଓ ପରବର୍ତ୍ତୀ ରେକର୍ଡ ଅପସାଦନ
- `Message::decode`：ଦୈର୍ଘ୍ୟ, ପଏଣ୍ଟର ସୁରକ୍ଷା, ପ୍ରତ୍ୟେକ ଅଂଶର ରେକର୍ଡ ସୀମା ଓ ପରେ ପଡ଼ୁଥିବା ବାଇଟ୍ ପ୍ରମାଣ କରି `Message` ରୂପେ ଡିକୋଡ଼ କରେ
- `encode_tcp_frame`：ଦୁଇ ବାଇଟ୍ ବୃହତ-ଅଗ୍ର ଦୈର୍ଘ୍ୟ ପ୍ରାବେଦକ ଯୋଡ଼େ, କଞ୍ଚା ବାର୍ତ୍ତା ଓ ଅତ୍ୟଧିକ ଦୈର୍ଘ୍ୟ ବାର୍ତ୍ତାକୁ ପ୍ରତ୍ୟାଖ୍ୟାନ କରେ
- `decode_tcp_frame_len`：ଦୁଇ ବାଇଟ୍ ବୃହତ-ଅଗ୍ର ଦୈର୍ଘ୍ୟ ପ୍ରାବେଦକ ପଢ଼େ, ଅଧା ପ୍ରାବେଦକ ଓ ଶୂନ ଦୈର୍ଘ୍ୟକୁ ପ୍ରତ୍ୟାଖ୍ୟାନ କରେ
- `hinfo_rfc8482`：`CPU` ହେଉଛି `RFC8482`, `OS` ଖାଲି ଥିବା `HINFO` ରେକର୍ଡ ପଲୋଡ଼ ଗଠନ କରେ

### ଡୋମେନ୍ ନାମ ଓ ପାଠ

- `normalize_name`：ଲେବଲ୍ ଓ ପୂର୍ଣ୍ଣ ନାମ ଦୈର୍ଘ୍ୟ ପ୍ରମାଣ କରେ, ଏକ ସ୍ୱତନ୍ତ୍ର ଅନ୍ତିମ ଡଟ୍ ଅପସାଦନ କରି ASCII ଛୋଟ ଅକ୍ଷରରେ ପରିଣତ କରେ, ମୂଳ ଡୋମେନ୍ ନାମ ପାଇଁ ଖାଲି ଶ୍ରେଣୀ ପ୍ରତ୍ୟାହ୍ନ କରେ
- `reverse_owner_key`：ଲେବଲ୍ ଅନୁଯାୟୀ ବିପରୀତ କ୍ରମରେ ASCII ଛୋଟ ଅକ୍ଷର ବାଇଟ୍ ନିର୍ଗତ କରେ ଏବଂ `\0` ଦ୍ୱାରା ଅଲଗା କରି ଶେଷ କରେ, ମୂଳ ଡୋମେନ୍ ନାମ ପାଇଁ ଖାଲି ବାଇଟ୍ ସମୂହ ପ୍ରତ୍ୟାହ୍ନ କରେ
- `encode_txt`：ଯେକୌଣସି ଦୈର୍ଘ୍ୟର ବାଇଟ୍ ଅଂଶକୁ ଅନେକ ଦୈର୍ଘ୍ୟ-ପ୍ରାବେଦକ ଅକ୍ଷର ଅଂଶରେ ବିଭକ୍ତ କରି ବୁଫରରେ ଲେଖେ, ଖାଲି ନିବେଶ ପାଇଁ ଏକ ଶୂନ ବାଇଟ୍ ଲେଖେ
- `decode_txt`：ଲାଗାମାତ୍ର ଅକ୍ଷର ଅଂଶ ପଢ଼େ ଏବଂ ସୁବିଧାହୀନ ଭାବରେ ବାଇଟ୍ ସମୂହରେ ସଂଯୋଜନ କରେ

### ସ୍ଥିରାଙ୍କ ଓ ପ୍ରକାର

- ପ୍ରୋଟୋକୋଲ୍ ସ୍ଥିରାଙ୍କ: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` ଏବଂ ବାର୍ତ୍ତା ମୁଖ୍ୟ ଅଂଶ ପ୍ରତୀକ ଅବସ୍ଥା `FLAG_*`
- ଗଣନା ପ୍ରକାର: `QType`, `RCode`, `RData`, `Error`
- ସ୍ତୃତ୍ପଣ୍ଡ: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
