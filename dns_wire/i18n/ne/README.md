# DNS प्याकेटको लाइन-फर्म्याट एन्कोडिङ र डिकोडिङ

`no_std` वातावरणका लागि DNS प्याकेट एन्कोडिङ–डिकोडिङ लाइब्रेरी, `alloc` मा निर्भर, `serde` र रेगुलर एक्सप्रेसनमा निर्भर छैन। यसले सन्देश हेडर, प्रश्न खण्ड, स्रोत रेकर्ड, डोमेन नाम कम्प्रेसन, अति लामो टेक्स्टका खण्डहरू र TCP लम्बाइ-प्रिफिक्स फ्रेमलाई समेट्छ; डिकोडिङ चरणमा कम्प्रेसन पोइन्टरका जम्प सङ्ख्या र दिशालाई कडाइका साथ सीमित गर्छ।

## विशेषताहरू

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` र अज्ञात प्रकार `Raw` को पूर्ण समर्थन
- डोमेन नाम एन्कोडिङमा स्थिर स्ट्याक क्षमताको कम्प्रेसन तालिका अन्तर्निहित छ, हिपमा ह्यास तालिका आवश्यक पर्दैन; साथै RFC 2782 अनुसार `SRV` का लक्ष्य डोमेन नाममा कम्प्रेसन निषेधित छ
- डोमेन नाम डिकोडिङमा कम्प्रेसन पोइन्टरलाई अनिवार्य रूपमा कडाइका साथ अगाडिको दिशातर्फ सङ्केत गर्नुपर्छ; पछाडि जम्प, आफैँमा सन्दर्भ, लूप, सीमाभन्दा बढी जम्प, अति लामो लेबल र अति लामो पूर्ण नाम अस्वीकार गरिन्छ
- अति लामो `TXT` लाई अक्षर-खण्डको अधिकतम सीमाअनुसार स्वतः विभाजन गरी एन्कोड गरिन्छ, डिकोडिङमा कुनै हानि नगरी जोडिन्छ र RSA-2048 सार्वजनिक कुञ्जीसम्बन्धी रेकर्डलाई सिधै समर्थन गर्छ
- `encode_with_limit` ले सीमा पार भए स्वतः अधूरो रेकर्ड पछि फर्काउँछ, `TC` फ्ल्याग सेट गर्छ र प्रत्येक खण्डको गणना अद्यावधिक गर्छ
- `reverse_owner_key` उल्टो-क्रम सानो-अक्षर कुञ्जी र `normalize_name` सामान्यीकरण फलन उपलब्ध छ, क्रमबद्ध कुञ्जी–मान भण्डारण र वाइल्डकार्ड उपसर्गको रिटर्नब्याक सजिलो बनाउन
- `hinfo_rfc8482` सहायक निर्माण तथा TCP लम्बाइ-प्रिफिक्स फ्रेमको एन्कोडिङ–डिकोडिङ उपलब्ध छ

## प्रयोग

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // डोमेन नाम सामान्यीकरण र उल्टो-क्रम कुञ्जी निर्माण
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // प्रतिक्रिया सन्देशको हेडर निर्माण
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // अति लामो TXT को स्वतः खण्डीकरण एन्कोडिङ, RFC 8482 HINFO र EDNS0 OPT सहित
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

  // एन्कोडिङ–डिकोडिङ र TCP फ्रेम प्याकेजिङ
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // प्याकेट लम्बाइ सीमित गरी स्वतः TC सेट गर्ने
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## इन्टरफेस विवरण

### सन्देश र फ्रेम

- `Message::encode`: पूर्ण DNS सन्देश एन्कोड गरी बाइट सरणी फिर्ता गर्छ
- `Message::encode_with_limit`: बाइटको अधिकतम सीमाअनुसार एन्कोड गर्छ; सीमा पार भए वर्तमान रेकर्ड पछि फर्काउँछ, `TC` सेट गर्छ र पछिका रेकर्ड काट्छ
- `Message::decode`: लम्बाइ, पोइन्टरको सुरक्षा, प्रत्येक रेकर्डको सीमा र अन्त्यमा रहेका बाइटहरूको जाँच गरी `Message` मा डिकोड गर्छ
- `encode_tcp_frame`: दुई-बाइटको बिग-एन्डियन लम्बाइ-प्रिफिक्स थप्छ; खाली प्याकेट र अति लामो प्याकेट अस्वीकार गर्छ
- `decode_tcp_frame_len`: दुई-बाइटको बिग-एन्डियन लम्बाइ-प्रिफिक्स पढ्छ; अधूरो प्रिफिक्स र शून्य लम्बाइ अस्वीकार गर्छ
- `hinfo_rfc8482`: `CPU` लाई `RFC8482` र `OS` लाई खाली राखेर `HINFO` रेकर्डको पेलोड निर्माण गर्छ

### डोमेन नाम र टेक्स्ट

- `normalize_name`: लेबल र पूर्ण नामको लम्बाइ जाँच गर्छ, अन्त्यमा रहेको एउटा बिन्दु हटाउँछ र ASCII सानो अक्षरमा रूपान्तरण गर्छ; रूट डोमेन नामले खाली स्ट्रिङ फिर्ता गर्छ
- `reverse_owner_key`: लेबलहरूलाई उल्टो क्रममा ASCII सानो अक्षरका बाइटका रूपमा प्रस्तुत गर्छ, प्रत्येकका बीच `\0` र अन्त्यमा पनि `\0` राख्छ; रूट डोमेन नामले खाली बाइट सरणी फिर्ता गर्छ
- `encode_txt`: जुनसुकै लम्बाइको बाइट स्लाइसलाई लम्बाइ-प्रिफिक्सयुक्त धेरै अक्षर-खण्डमा विभाजन गरी बफरमा लेख्छ; खाली इनपुटले एउटा शून्य-बाइट लेख्छ
- `decode_txt`: लगातार अक्षर-खण्डहरू पढी कुनै हानि नगरी बाइट सरणीमा जोड्छ

### स्थिराङ्क र प्रकारहरू

- प्रोटोकल स्थिराङ्क: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` र सन्देश हेडरका फ्ल्यागहरू `FLAG_*`
- एन्युमेरेसन प्रकार: `QType`, `RCode`, `RData`, `Error`
- संरचनाहरू: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
