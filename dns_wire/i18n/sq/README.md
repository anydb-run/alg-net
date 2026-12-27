# Kodimi/çkodimi i formatit të rrjetit për mesazhet DNS

Bibliotekë kodimi/çkodimi për mesazhet DNS në mjedis `no_std`, me varësi nga `alloc`, pa varësi nga `serde` dhe shprehjet e rregulluara. Përmban kryen e mesazhit, pjesën e pyetjeve, regjistrat e burimeve, kompresimin e emrave të domainit, ndarjen e tekstit me gjatësi të madhe dhe kornizat me paraprak gjatësie TCP, dhe kufizon rreptisht numrin dhe drejtimin e pointerëve kompresues gjatë fazës së çkodimit.

## Vetitë

- Mbështet plotësisht `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` dhe tipin e panjohur `Raw`
- Kodimi i emrave të domainit përdor tabelë kompresimi me kapacitet të fiksuar në stack, pa nevojë për tabelë hash në stiv, dhe sipas RFC 2782 çaktivizon kompresimin për emrat e destinacionit `SRV`
- Çkodimi i emrave të domainit kërkon që pointerët kompresues të tregojnë vetëm drejt kryes dhe e refuzon çdo përparim, vetë-referencë, cikël, numër tepruar i kërcimeve, etiketë tepruarisht të gjata dhe emër të plotë tepruarisht të gjatë
- `TXT` me gjatësi të madhe kodohet automatikisht duke u ndarë sipas kufirit të segmenteve të karaktereve; gjatë çkodimit bashkohet pa humbje, duke mbështetur drejtë regjistrat e tipit çelës publik RSA-2048
- `encode_with_limit` te kufiri kthen automatikisht regjistrat e papërfunduara, vendos shenjen `TC` dhe përditëson numërimet e secilit segment
- Ofron funksionet `reverse_owner_key` për çelës me renditje të kundërt në shkronja të vogla dhe `normalize_name` për normalizim, të dobishëm për ruajtje të rendit të çelës-vlerave dhe rikthim me prefiks të thjeshtë
- Ofron ndihmës `hinfo_rfc8482` për konstrukt dhe kodim/çkodim i kornizave me paraprak gjatësie TCP

## Përdorimi

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalizimi i domainit dhe gjenerimi i çelësit me renditje të kundërt
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Ndërtimi i kryesë së përgjigjes
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Kodim automatik me segmente TXT me gjatësi të madhe, me HINFO RFC 8482 dhe EDNS0 OPT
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

  // Kodim/çkodim dhe inkapsulim i kornizave TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Kufizimi i gjatësisë së mesazhit dhe vendosja automatike e TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Shpjegimi i ndërfaqes

### Mesazhet dhe kornizat

- `Message::encode`: Kodon një mesazh DNS të plotë dhe kthen një vektor bajtesh
- `Message::encode_with_limit`: Kodifikon sipas kufirit te byte-ve; ne tejkalimin e kufirit, anuloje regjistrimin aktual, vendos `TC` dhe preren regjistrimet e ardhshme
- `Message::decode`: Verifikon gjatesine, sigurine e treguesve, kufijte e regjistrimeve te cdo segmenti dhe byte-t ndjekese, pastaj i dekodifikon ne `Message`
- `encode_tcp_frame`: Shton nje para-denje gjatesie me dy byte ne renditje te madhe; rifjalon paketat bosh dhe ato te gjata miper kufirin
- `decode_tcp_frame_len`: Lexon para-denjen e gjatesise me dy byte ne renditje te madhe; rifjalon para-denjen e prere dhe gjatesine zero
- `hinfo_rfc8482`: Nderton ngarkesen e regjistrimit `HINFO` me `CPU` te vendosur ne `RFC8482` dhe `OS` te bosh

### Emra domaini dhe tekst

- `normalize_name`: Verifikon gjatesine e etiketave dhe te emrit te plote, hiq nje pike te fundit te vetme dhe kthen ne te vogla ASCII; emri kryesor kthen varg bosh
- `reverse_owner_key`: Perdhen byte-t e vegjel ASCII te etiketave ne renditje te anasjellte, me ndarje dhe mbyllje me `\0`; emri kryesor kthen nje array byte bosh
- `encode_txt`: Ndan nje pjese byte te gjatesi te cilodoro ne segmente me para-denje gjatesie dhe i shkruan ne buffer; hyrja e bosh shkron nje byte zero te vetem
- `decode_txt`: Lexon segmente te vazhdueshme karakteresh dhe i bashkon pa humbje ne nje array byte

### Konstantet dhe llojet

- Konstante te protokollit: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` dhe shenjat e kokese te mesazhit `FLAG_*`
- Llojet e enumerimeve: `QType`, `RCode`, `RData`, `Error`
- Strukturat: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
