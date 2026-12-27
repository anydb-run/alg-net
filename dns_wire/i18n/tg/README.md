# Кодировка ва декодировкаи формати хаттии паёми DNS

Китоби кодировка ва декодировкаи паёмҳои DNS барои муҳити `no_std`, ки ба `alloc` вобаста аст, аммо ба `serde` ва ифодаҳои муқаррарӣ вобаста нест. Сарлавҳа, қисми савол, сабтҳои захира, фишурдани номҳои доменӣ, тақсимоти матнҳои аз ҳад тӯлонӣ ва чаҳорчӯбаҳои префикси дарозии TCP-ро фаро мегирад ва дар марҳилаи декодировка шумора ва самти ҷаҳишҳои нуқтаҳои фишурдаро қатъиян маҳдуд мекунад.

## Хусусиятҳо

- Пурра дастгирии `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` ва навъи номаълуми `Raw`
- Кодкунонии номҳои доменӣ ҷадвали фишурдашавии дохилии дорои иқтидори собити стекро дорад, ба ҷадвали хештании ройда зарурат надорад, ва мувофиқи RFC 2782 фишурдани номҳои домении ҳадафи `SRV`-ро мамнӯъ мекунад
- Декодировкаи номҳои доменӣ нуқтаҳои фишурдаро маҷбур ба инъикоси қатъии пешакӣ мекунад; ҷаҳишҳои пеш, истинод ба худ, даврҳо, шумораи зиёди ҷаҳишҳо, тамғаҳои аз ҳад тӯлонӣ ва номи пурраи аз ҳад тӯлониро рад мекунад
- `TXT`-ҳои аз ҳад тӯлонӣ автоматикӣ мувофиқи ҳадди максималии қисмҳои аломатӣ тақсим ва код карда мешаванд; ҳангоми декодировка бе талафот пайваст шуда, мустақиман сабтҳои калиди умумии RSA-2048-ро дастгирӣ мекунанд
- `encode_with_limit` ҳангоми аз ҳад гузаштан сабтҳои нокاملро автоматикӣ бармегардонад, аломати `TC`-ро мекушояд ва шумораи ҳар як қисмро навсозӣ мекунад
- `reverse_owner_key` барои калиди хурди ASCII бо тартиби баръакс ва `normalize_name` барои яксонсозӣ пешниҳод мешаванд, ки нигоҳдории тартибдоштаи калиду арзишҳо ва баргашт ба префикси ҷойнишиниро осон мекунанд
- `hinfo_rfc8482` барои сохтани ёрдамчӣ ва кодировка/декодировкаи чаҳорчӯбаҳои префикси дарозии TCP пешниҳод мешавад

## Истифода

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Яксонсозии номҳои доменӣ ва тавлиди калиди баръакс
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Сохтани сарлавҳаи паёми ҷавоб
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Кодкунонии автоматии қисмҳои TXT-и аз ҳад тӯлонӣ бо HINFO мувофиқи RFC 8482 ва EDNS0 OPT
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

  // Кодировка, декодировка ва муҳоссаба ба чаҳорчӯбаи TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Маҳдуд кардани дарозии паём ва кушодани автоматии аломати TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Шарҳи интерфейсҳо

### Паёмҳо ва чаҳорчӯбаҳо

- `Message::encode`: паёми пурраи DNS-ро код карда, массиви байтҳоро бармегардонад
- `Message::encode_with_limit`: мувофиқи ҳадди максималии байтҳо код мекунад; ҳангоми аз ҳад гузаштан сабти ҷориро бармегардонад, аломати `TC`-ро мекушояд ва сабтҳои минбаъдаро мебурад
- `Message::decode`: дарозӣ, бехатарии нуқтаҳо, сарҳадҳои сабтҳои ҳар қисм ва байтҳои боқимондаро санҷида, ба `Message` декод мекунад
- `encode_tcp_frame`: префикси дубайтии калон-кунҷии дарозиро илова мекунад ва паёмҳои холӣ ё аз ҳад тӯлониро рад мекунад
- `decode_tcp_frame_len`: префикси дубайтии калон-кунҷии дарозиро мехонад ва префикси буридашуда ё дарозии сифрро рад мекунад
- `hinfo_rfc8482`: бори кории сабти `HINFO`-ро бо `CPU` ба `RFC8482` ва `OS` холӣ месозад

### Номҳои доменӣ ва матнҳо

- `normalize_name`: дарозии тамғаҳо ва номи пурраро санҷида, нуқтаи ягонаи охирро хориҷ карда, ба ҳарфҳои хурди ASCII табдил медиҳад; барои домени реша пайдоиши холӣро бармегардонад
- `reverse_owner_key`: байтҳои ҳарфҳои хурди ASCII-ро бо тартиби баръакси тамғаҳо бароварда, онҳоро бо `\0` ҷудо карда, дар охир ба анҷом мерасонад; барои домени реша массиви байтии холӣро бармегардонад
- `encode_txt`: ҳар гуна пораи байтиро ба чандин қисми аломатии дорои префикси дарозӣ тақсим карда, ба буфер менависад; барои вуруди холӣ як байти сифрӣ менависад
- `decode_txt`: қисмҳои пайдарпайи аломатҳоро хонда, онҳоро бе талафот ба массиви байтҳо пайваст мекунад

### Доимӣҳо ва навъҳо

- Доимӣҳои протокол: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` ва аломатҳои сарлавҳаи паём `FLAG_*`
- Навъҳои перечислени: `QType`, `RCode`, `RData`, `Error`
- Сохторҳо: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
