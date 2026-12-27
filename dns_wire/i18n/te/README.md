# DNS సందేశ లైన్ ఫార్మాట్ ఎన్‌కోడింగ్-డీకోడింగ్

`no_std` వాతావరణం కోసం DNS సందేశ ఎన్‌కోడింగ్-డీకోడింగ్ లైబ్రరీ; `alloc`‌పై ఆధారపడుతుంది, `serde` మరియు రెగ్యులర్ ఎక్స్‌ప్రెషన్‌లపై ఆధారపడదు. మెసేజ్ హెడర్, ప్రశ్న భాగం, వనరు రికార్డులు, డొమైన్ నామ కంప్రెషన్, అతిదీర్ఘ టెక్స్ట్ సెగ్మెంటేషన్ మరియు TCP పొడవు ప్రీఫిక్స్ ఫ్రేమ్‌లను కవర్ చేస్తుంది; డీకోడింగ్ దశలో కంప్రెషన్ పాయింటర్ జంప్‌ల సంఖ్య మరియు దిశను కఠినంగా పరిమితం చేస్తుంది.

## ఫీచర్లు

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` మరియు తెలియని రకమైన `Raw`‌లను పూర్తిగా మద్దతు ఇస్తుంది
- డొమైన్ నామ ఎన్‌కోడింగ్‌లో స్థిర స్టాక్ సామర్థ్యం గల కంప్రెషన్ టేబుల్ అంతర్నిర్మితంగా ఉంది; హీప్‌పై హాష్ టేబుల్ అవసరం లేదు. అలాగే RFC 2782 ప్రకారం `SRV` లక్ష్య డొమైన్ నామాలకు కంప్రెషన్‌ను నిషేధిస్తుంది
- డొమైన్ నామ డీకోడింగ్‌లో కంప్రెషన్ పాయింటర్‌లు కఠినంగా ముందుదిశలో మాత్రమే సూచించాలి; ముందుకు జంప్, స్వయం-రిఫరెన్స్, లూప్‌లు, పరిమితి మించిన జంప్‌లు, అతిదీర్ఘ లేబుల్‌లు మరియు అతిదీర్ఘ పూర్తి నామాలను తిరస్కరిస్తుంది
- అతిదీర్ఘ `TXT`‌లను అక్షర సెగ్మెంట్ పరిమితికి అనుగుణంగా స్వయంచాలకంగా విభజించి ఎన్‌కోడ్ చేస్తుంది; డీకోడింగ్‌లో నష్టం లేకుండా మళ్లీ కలుపుతుంది, అలాగే RSA-2048 పబ్లిక్-కీ రకం రికార్డులను నేరుగా మద్దతు ఇస్తుంది
- `encode_with_limit` పరిమితిని మించినప్పుడు పూర్తి కాని రికార్డులను స్వయంచాలకంగా రోల్‌బ్యాక్ చేసి, `TC` ఫ్లాగ్‌ను సెట్ చేసి, ప్రతి సెగ్మెంట్ లెక్కను నవీకరిస్తుంది
- `reverse_owner_key` రివర్స్-క్రమ లోయర్‌కేస్ కీ మరియు `normalize_name` నార్మలైజేషన్ ఫంక్షన్‌లను అందిస్తుంది; క్రమబద్ధమైన కీ-వాల్యూ స్టోరేజ్ మరియు వైల్డ్‌కార్డ్ ప్రీఫిక్స్ రిట్రీట్‌కు సౌకర్యం కల్పిస్తుంది
- `hinfo_rfc8482` సహాయక నిర్మాణం మరియు TCP పొడవు ప్రీఫిక్స్ ఫ్రేమ్ ఎన్‌కోడింగ్-డీకోడింగ్‌ను అందిస్తుంది

## ఉపయోగం

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // డొమైన్ నామ నార్మలైజేషన్ మరియు రివర్స్-క్రమ కీ రచన
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // స్పందన మెసేజ్ హెడర్ నిర్మాణం
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // అతిదీర్ఘ TXT స్వయంచాలక సెగ్మెంటేషన్ ఎన్‌కోడింగ్, RFC 8482 HINFO మరియు EDNS0 OPTతో సహా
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

  // ఎన్‌కోడింగ్-డీకోడింగ్ మరియు TCP ఫ్రేమ్ ఎన్‌క్యాప్సులేషన్
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // సందేశ పొడవును పరిమితం చేసి స్వయంచాలకంగా TC సెట్ చేయడం
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## ఇంటర్‌ఫేస్ వివరణ

### సందేశాలు మరియు ఫ్రేమ్‌లు

- `Message::encode`: పూర్తి DNS సందేశాన్ని ఎన్‌కోడ్ చేసి బైట్ అరేను తిరిగి ఇస్తుంది
- `Message::encode_with_limit`: బైట్ పరిమితికి అనుగుణంగా ఎన్‌కోడ్ చేస్తుంది; పరిమితిని మించినప్పుడు ప్రస్తుత రికార్డును రోల్‌బ్యాక్ చేసి, `TC` సెట్ చేసి, తదుపరి రికార్డులను కత్తిరిస్తుంది
- `Message::decode`: పొడవు, పాయింటర్ భద్రత, ప్రతి రికార్డు భాగం సరిహద్దులు మరియు అనంతర బైట్‌లను ధృవీకరించిన తర్వాత `Message`గా డీకోడ్ చేస్తుంది
- `encode_tcp_frame`: రెండు-బైట్ బీగ్-ఎండియన్ పొడవు ప్రీఫిక్స్‌ను జోడిస్తుంది; ఖాళీ సందేశాలు మరియు అతిదీర్ఘ సందేశాలను తిరస్కరిస్తుంది
- `decode_tcp_frame_len`: రెండు-బైట్ బీగ్-ఎండియన్ పొడవు ప్రీఫిక్స్‌ను చదువుతుంది; అర్ధంగా కత్తిరించిన ప్రీఫిక్స్‌లు మరియు శూన్య పొడవును తిరస్కరిస్తుంది
- `hinfo_rfc8482`: `CPU`ను `RFC8482`గా, `OS`ను ఖాళీగా ఉంచి `HINFO` రికార్డు పేలోడ్‌ను నిర్మిస్తుంది

### డొమైన్ నామాలు మరియు టెక్స్ట్

- `normalize_name`: లేబుల్ మరియు పూర్తి నామ పొడవులను ధృవీకరించి, ఒకే తుది పాయింట్‌ను తొలగించి ASCII లోయర్‌కేస్‌కు మారుస్తుంది; రూట్ డొమైన్ నామానికి ఖాళీ స్ట్రింగ్‌ను తిరిగి ఇస్తుంది
- `reverse_owner_key`: లేబుల్‌లను రివర్స్ క్రమంలో ASCII లోయర్‌కేస్ బైట్‌లుగా అవుట్‌పుట్ చేసి, వాటిని `\0`తో వేరుచేసి చివరలో కూడా `\0` జోడిస్తుంది; రూట్ డొమైన్ నామానికి ఖాళీ బైట్ అరేను తిరిగి ఇస్తుంది
- `encode_txt`: ఏ పొడవైన బైట్ స్లైస్‌నైనా పొడవు ప్రీఫిక్స్‌తో కూడిన అక్షర సెగ్మెంట్‌లుగా విభజించి బఫర్‌లో రాస్తుంది; ఖాళీ ఇన్‌పుట్‌కు ఒకే శూన్య బైట్‌ను రాస్తుంది
- `decode_txt`: వరుస అక్షర సెగ్మెంట్‌లను చదివి నష్టం లేకుండా మళ్లీ కలుపుతూ బైట్ అరేను తిరిగి ఇస్తుంది

### స్థిరాంకాలు మరియు రకాలు

- ప్రోటోకాల్ స్థిరాంకాలు: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` మరియు మెసేజ్ హెడర్ ఫ్లాగ్‌లు `FLAG_*`
- ఎన్యుమరేషన్ రకాలు: `QType`, `RCode`, `RData`, `Error`
- స్ట్రక్టర్‌లు: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
