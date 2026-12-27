# DNS संदेश-रेषा स्वरूपाचे एन्कोडिंग व डिकोडिंग

`no_std` वातावरणासाठी DNS संदेश-रेषा एन्कोडिंग-डिकोडिंग लायब्ररी; `alloc` वर अवलंबून असून `serde` आणि रेग्युलर एक्सप्रेशनवर अवलंबून नाही. संदेश-शीर्षक, प्रश्न-विभाग, संसाधन-नोंदी, डोमेन-नाव संपीडन, अतिलंब टेक्स्टचे विभाजन आणि TCP लांबी-पूर्वप्रत्यय फ्रेम यांचा समावेश करते; डिकोडिंगदरम्यान संपीडन-पॉइंटरच्या उड्यांची संख्या आणि दिशा कडकपणे मर्यादित करते.

## वैशिष्ट्ये

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` आणि अज्ञात प्रकार `Raw` यांचा पूर्ण समर्थन
- डोमेन-नाव एन्कोडिंगमध्ये स्थिर स्टॅक-क्षमतेची संपीडन-तालिका अंतर्भुक्त आहे; हीपवर हॅश-तालिकेची गरज नाही. तसेच RFC 2782 नुसार `SRV` च्या लक्ष्य-डोमेनवर संपीडन निषिद्ध केले आहे
- डोमेन-नाव डिकोडिंगमध्ये संपीडन-पॉइंटर कडकपणे पूर्वदिशेने संकेत देतो; पूर्व-उड, स्व-संदर्भ, लूप, मर्यादेपेक्षा अधिक उड्या, अतिलंब लेबले आणि अतिलंब संपूर्ण नावे नाकारली जातात
- अतिलंब `TXT` स्वयंचलितपणे वर्ण-विभागांच्या कमाल मर्यादेनुसार विभाजित करून एन्कोड केले जाते; डिकोडिंगदरम्यान ते कोणताही डेटा न गमावता जोडले जाते आणि थेट RSA-2048 सारख्या सार्वजनिक-की नोंदींना समर्थन देते
- `encode_with_limit` मर्यादा ओलांडल्यास अपूर्ण नोंद स्वयंचलितपणे मागे घेते, `TC` फ्लॅग सेट करते आणि प्रत्येक विभागाची संख्या अद्ययावत करते
- `reverse_owner_key` हे उलटे लहान-अक्षर की आणि `normalize_name` हे प्रमाणीकरण फलन उपलब्ध करून देते; त्यामुळे क्रमबद्ध की-मूल्य संग्रह आणि वाइल्डकार्ड उपसर्ग-मागेहट सोपे होते
- `hinfo_rfc8482` सहाय्यक निर्मिती तसेच TCP लांबी-पूर्वप्रत्यय फ्रेमचे एन्कोडिंग-डिकोडिंग उपलब्ध करून देते

## वापर

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // डोमेन-नाव प्रमाणीकरण आणि उलटे की निर्मिती
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // प्रतिसाद संदेश-शीर्षक निर्मिती
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // अतिलंब TXT स्वयंचलित विभाजन-एन्कोडिंग, RFC 8482 HINFO आणि EDNS0 OPT सह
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

  // एन्कोडिंग-डिकोडिंग आणि TCP फ्रेम पॅकेजिंग
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // संदेशाची लांबी मर्यादित करून स्वयंचलितपणे TC सेट करणे
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## इंटरफेस स्पष्टीकरण

### संदेश आणि फ्रेम

- `Message::encode`: संपूर्ण DNS संदेश एन्कोड करून बाइट-अॅरे परत करते
- `Message::encode_with_limit`: बाइट-मर्यादेनुसार एन्कोड करते; मर्यादा ओलांडल्यास सध्याची नोंद मागे घेते, `TC` सेट करते आणि पुढील नोंदी कापते
- `Message::decode`: लांबी, पॉइंटर-सुरक्षितता, प्रत्येक नोंदीच्या सीमा आणि अंतिम बाइट्स तपासून `Message` मध्ये डिकोड करते
- `encode_tcp_frame`: दोन-बाइटचा बिग-एंडियन लांबी-पूर्वप्रत्यय जोडते; रिक्त किंवा अतिलंब संदेश नाकारते
- `decode_tcp_frame_len`: दोन-बाइटचा बिग-एंडियन लांबी-पूर्वप्रत्यय वाचते; अपूर्ण पूर्वप्रत्यय आणि शून्य-लांबी नाकारते
- `hinfo_rfc8482`: `CPU` म्हणून `RFC8482` आणि `OS` रिक्त असलेला `HINFO` नोंद-पेलोड निर्माण करते

### डोमेन-नावे आणि टेक्स्ट

- `normalize_name`: लेबले आणि संपूर्ण नावाची लांबी तपासते, शेवटचा एकल बिंदू काढून टाकते आणि ASCII लहान अक्षरांमध्ये रूपांतरित करते; रूट डोमेनसाठी रिक्त स्ट्रिंग परत करते
- `reverse_owner_key`: लेबले उलट्या क्रमाने ASCII लहान-अक्षर बाइट्समध्ये आणि `\0` ने विभाजित करून किंवा समाप्त करून परत करते; रूट डोमेनसाठी रिक्त बाइट-अॅरे परत करते
- `encode_txt`: कोणत्याही लांबीचा बाइट-स्लाइस अनेक लांबी-पूर्वप्रत्यय वर्ण-विभागांमध्ये विभाजित करून बफरमध्ये लिहिते; रिक्त इनपुटसाठी एक शून्य-बाइट लिहिते
- `decode_txt`: सलग वर्ण-विभाग वाचून कोणताही डेटा न गमावता बाइट-अॅरेमध्ये जोडते

### स्थिरांक आणि प्रकार

- प्रोटोकॉल स्थिरांक: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` तसेच संदेश-शीर्षक फ्लॅग `FLAG_*`
- एन्युम प्रकार: `QType`, `RCode`, `RData`, `Error`
- संरचना: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
