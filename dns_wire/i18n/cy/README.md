# Amgodi a chodi fformat gwaen negesau DNS

Llyfrgell amgodi a chodi negesau DNS mewn amgylchedd `no_std`, yn dibynnu ar `alloc`, heb ddefnyddio `serde` na mynegiadau rheg. Mae'n cwmpasu pen neges, segment gofyniad, cofnodion adnodd, crympwydd enw parth, segmentau testun hir a fframiau blaen-geirion hyd TCP, gan gyfyngu'n llym nifer a chyfeiriad naid pwyntyddion crympwydd yn y cam amgoddi.

## Nodweddau

- Cefnogaeth lawn ar `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` a'r math anadnabyddedig `Raw`
- Mae amgodi enw parth yn cynnwys tabl crympwydd o gyllid stac sefydlog, heb orfod tabl hash ar y bwrdd, ac yn analluog cymprebu ar enw parth targed `SRV` yn ôl RFC 2782
- Mae amgoddi enw parth yn gorfodi pwyntyddion crympwydd i bwyntio ymlaen yn llym, gan wrthod naid ymlaen, cyfeiriadau hun, cylchoedd, nifer naidadwaith, labeloedd hir a henwau llawn hir
- Mae `TXT` hir yn cael ei haniaelu'n awtomatig yn un â'r uchafswm segment testun wrth amgodi, cael ei uno heb golli gwybodaeth wrth amgoddi, gan gynnal yn uniongyrchol cofnodion math allwedd gyhoeddus RSA-2048
- Wrth orodi'r terfyn, mae `encode_with_limit` yn ail-leoli cofnodion anghwblhewol yn awtomatig, gosod y baner `TC` ac diweddaru cyfrifon pob segment
- Mae `reverse_owner_key` yn darparu allwedd gwrthdro is-deu a `normalize_name` yn darparu ffwythiant normalu, sy'n gwella storio allwedd-gwerth trefnedig a thrafnidiaid rhag-geirion golygfaol
- Mae `hinfo_rfc8482` yn darparu cymorth adeiladu a amgodi/chodi fframiau TCP gyda blaen-geirion hyd

## Defnydd

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalu enw parth a chynhyrchu allwedd gwrthdro
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Adeiladu pen neges adyst
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Amgodi segmentau `TXT` hir yn awtomatig, gydag `HINFO` RFC 8482 a `OPT` EDNS0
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

  // Amgodi a chodi a phasu ffram TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Cyfyngu hyd y neges ac gosod `TC` yn awtomatig
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Dadansoddiad rhyngwyneb

### Negesau a fframiau

- `Message::encode`: amgoddi neges DNS lawn a dychwelyd array byte
- `Message::encode_with_limit`: amgoddi yn ôl terfyn byted, ail-leoli'r cofnod cyfredol, gosod `TC` a thorri cofnodion diwedyn ar orodi'r terfyn
- `Message::decode`: cadarnhau hyd, diogelrwydd pwyntyddion, ffiniau cofnodion pob segment a byteiau dilynol cyn amgoddi i `Message`
- `encode_tcp_frame`: ychwanegu blaen-geirion hyd dau byt mawr-endi, gwrthod negesau gwag a negesau hir
- `decode_tcp_frame_len`: darllen blaen-geirion hyd dau byt mawr-endi, gwrthod blaen-geirion torri a hyd sero
- `hinfo_rfc8482`: adeiladu llwyth cofnod `HINFO` gyda `CPU` fel `RFC8482` a `OS` yn wag

### Enw parth a thestun

- `normalize_name`: cadarnhau hyd labelau a henw llawn, tynnu pwynt terfyn unig ac ynysu i is-deu ASCII, dychwelyd cadn argwyd os enw rhwyd
- `reverse_owner_key`: allbwn byteiau is-deu ASCII mewn trefn gwrthdro labelau ac yn eu rhannu a'u gorau gyda `\0`, dychwelyd array byte gwag os enw rhwyd
- `encode_txt`: haniaelu segment byte ar unrhyw hyd i fwy na segment cymeriad unig gyda blaen-geirion hyd a'u ysgrifennu i'r bwrdd, ysgrifennu byt sero unig os mewnosod gwag
- `decode_txt`: darllen segmentau cymeriad cynnus a'u huno heb golli gwybodaeth i array byte

### Cysonion a mathau

- Cysonion protocol: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` a baneriau pen neges `FLAG_*`
- Mathau enum: `QType`, `RCode`, `RData`, `Error`
- Strwythurau: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
