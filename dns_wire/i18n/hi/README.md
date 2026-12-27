# DNS पैकेट वायर-फॉर्मेट का एन्कोडिंग और डिकोडिंग

`no_std` वातावरण के लिए DNS पैकेट एन्कोडिंग-डिकोडिंग लाइब्रेरी, जो `alloc` पर निर्भर करती है, पर `serde` और रेगुलर एक्सप्रेशन पर नहीं। इसमें मैसेज हेडर, क्वेश्चन सेक्शन, रिसोर्स रिकॉर्ड, डोमेन नाम कंप्रेशन, अति-लंबे टेक्स्ट का सेगमेंटेशन और TCP लेंथ-प्रीफ़िक्स फ़्रेम शामिल हैं; डिकोडिंग चरण में कंप्रेशन पॉइंटर की जंप संख्या और दिशा को सख्ती से सीमित किया जाता है।

## विशेषताएँ

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` और अज्ञात प्रकार `Raw` का पूर्ण समर्थन
- डोमेन नाम एन्कोडिंग में अंतर्निहित स्थिर-स्टैक क्षमता वाली कंप्रेशन तालिका है, जिसे हीप पर हैश टेबल की आवश्यकता नहीं; RFC 2782 के अनुसार `SRV` के लक्ष्य डोमेन नामों के लिए कंप्रेशन अक्षम है
- डोमेन नाम डिकोडिंग में कंप्रेशन पॉइंटर के लिए सख्ती से केवल अग्र-दिशा संदर्भ अनिवार्य है; पश्च-जंप, स्व-संदर्भ, लूप, सीमा-से-अधिक जंप, अति-लंबे लेबल और अति-लंबे पूर्ण नाम अस्वीकार किए जाते हैं
- अति-लंबे `TXT` को स्वतः कैरेक्टर-सेगमेंट अधिकतम सीमा के अनुसार विभाजित करके एन्कोड किया जाता है; डिकोडिंग पर बिना हानि के पुनः जोड़ा जाता है, जिससे RSA-2048 पब्लिक-की प्रकार के रिकॉर्ड का सीधा समर्थन होता है
- `encode_with_limit` अधिकतम सीमा पार होने पर अधूरे रिकॉर्ड को स्वतः रोलबैक करता है, `TC` फ़्लैग सेट करता है और प्रत्येक सेगमेंट की गिनती अपडेट करता है
- `reverse_owner_key` रिवर्स-ऑर्डर लोअरकेस की और `normalize_name` नॉर्मलाइज़ेशन फ़ंक्शन उपलब्ध कराए जाते हैं, जो क्रमबद्ध की-वैल्यू स्टोरेज और वाइल्डकार्ड प्रीफ़िक्स रिट्रीट के लिए सुविधाजनक हैं
- `hinfo_rfc8482` सहायक निर्माण और TCP लेंथ-प्रीफ़िक्स फ़्रेम का एन्कोडिंग-डिकोडिंग उपलब्ध कराया गया है

## उपयोग

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // डोमेन नाम नॉर्मलाइज़ेशन और रिवर्स-ऑर्डर की जनरेशन
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // रिस्पॉन्स मैसेज हेडर का निर्माण
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // अति-लंबे TXT का स्वतः सेगमेंटेशन एन्कोडिंग, RFC 8482 HINFO और EDNS0 OPT के साथ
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

  // एन्कोडिंग-डिकोडिंग और TCP फ़्रेम एनकैप्सुलेशन
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // पैकेट लंबाई को सीमित करना और स्वतः TC सेट करना
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## इंटरफ़ेस विवरण

### पैकेट और फ़्रेम

- `Message::encode`: पूर्ण DNS पैकेट को एन्कोड करता है और बाइट ऐरे लौटाता है
- `Message::encode_with_limit`: बाइट अधिकतम सीमा के अनुसार एन्कोड करता है; सीमा पार होने पर वर्तमान रिकॉर्ड को रोलबैक करता है, `TC` सेट करता है और अगले रिकॉर्ड को काट देता है
- `Message::decode`: लंबाई, पॉइंटर सुरक्षा, प्रत्येक सेगमेंट-रिकॉर्ड की सीमाओं और ट्रेलिंग बाइट्स की सत्यापना के बाद `Message` में डिकोड करता है
- `encode_tcp_frame`: दो-बाइट बिग-एंडियन लेंथ प्रीफ़िक्स जोड़ता है; खाली पैकेट और अति-लंबे पैकेट को अस्वीकार करता है
- `decode_tcp_frame_len`: दो-बाइट बिग-एंडियन लेंथ प्रीफ़िक्स पढ़ता है; अधूरा प्रीफ़िक्स और शून्य लंबाई को अस्वीकार करता है
- `hinfo_rfc8482`: `CPU` को `RFC8482` और `OS` को खाली रखकर `HINFO` रिकॉर्ड पेलोड का निर्माण करता है

### डोमेन नाम और टेक्स्ट

- `normalize_name`: लेबल और पूर्ण नाम की लंबाई सत्यापित करता है, एकल ट्रेलिंग डॉट हटाकर ASCII लोअरकेस में परिवर्तन करता है; रूट डोमेन नाम पर खाली स्ट्रिंग लौटाता है
- `reverse_owner_key`: लेबलों को उल्टे क्रम में ASCII लोअरकेस बाइट्स के रूप में आउटपुट करता है, `\0` से विभक्त और अंत में भी `\0`; रूट डोमेन नाम पर खाली बाइट ऐरे लौटाता है
- `encode_txt`: किसी भी लंबाई के बाइट स्लाइस को कई लेंथ-प्रीफ़िक्स कैरेक्टर-सेगमेंट में विभाजित करके बफ़र में लिखता है; खाली इनपुट पर एक शून्य-बाइट लिखता है
- `decode_txt`: लगातार कैरेक्टर-सेगमेंट पढ़कर बिना हानि के बाइट ऐरे में जोड़ता है

### स्थिरांक और प्रकार

- प्रोटोकॉल स्थिरांक: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` और मैसेज-हेडर फ़्लैग `FLAG_*`
- एनम प्रकार: `QType`, `RCode`, `RData`, `Error`
- स्ट्रक्चर: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
