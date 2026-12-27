# Кадараванне і дэкадараванне паведамленняў DNS у сеткавым фармаце

Бібліятэка кадаравання і дэкадаравання паведамленняў DNS для асяроддзя `no_std`; залежыць ад `alloc`, не залежыць ад `serde` і рэгулярных выразоў. Покрывае загаловак паведамлення, секцыю пытанняў, запісы рэсурсаў, сцісканне даменаў, расшчапленне звышдаўжых тэкстаў і кадры з байтавым прэфіксам даўжыні для TCP; на этапе дэкадаравання строга абмяжоўвае колькасць і напрамак скачкоў указнікаў сціскання.

## Асаблівасці

- Поўная падтрымка тыпаў `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` і невядомага тыпу `Raw`
- Кадараванне даменаў уключае ўбудаваную табліцу сціскання з фіксаванай стэкавай ёмістасцю, без неабходнасці хэш-табліцы ў кучы; паводле RFC 2782 сцісканне забаронена для даменаў-мэт у `SRV`
- Дэкадараванне даменаў патрабуе, каб указнікі сціскання накіроўваліся строга наперад; адхіляюцца скачкі назад, самаспылкі, цыклы, перавышэнне дапушчальнай колькасці скачкоў, звышдаўжыя меткі і звышдаўжыя поўныя імёны
- Звышдаўжыя `TXT` аўтаматычна расшчапляюцца і кадаруюцца паводле максімальнай даўжыні сегмента сімвалаў; пры дэкадараванні яны без страт злучаюцца назад, што непасрэдна падтрымлівае запісы з публічнымі ключамі RSA-2048
- `encode_with_limit` пры перавышэнні абмежавання аўтаматычна адкочвае няпоўны запіс, устаўляе сцяг `TC` і абнаўляе лічбавікі ўсіх секцый
- Прадастаўляюцца `reverse_owner_key` для стварэння ключа ў адваротным парадку з малымі літарамі і `normalize_name` для нармалізацыі імен, што спрашчае захаванне парадкаваных пар ключ—значэнне і адкат да падстаўных прыставак
- Прадастаўляюцца `hinfo_rfc8482` для дапаможнага стварэння запісаў, а таксама кадараванне і дэкадараванне кадраў з прэфіксам даўжыні TCP

## Выкарыстанне

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Нармалізацыя дамена і стварэнне адваротнага ключа
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Стварэнне загаловака адказнага паведамлення
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Аўтаматычнае расшчапленне звышдаўжых TXT на сегменты кадаравання, з даданнем HINFO паводле RFC 8482 і EDNS0 OPT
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

  // Кадараванне/дэкадараванне і ўпакоўка ў кадры TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Абмежаванне даўжыні паведамлення і аўтаматычная ўстаноўка сцяга TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Апісанне інтэрфейсаў

### Паведамленні і кадры

- `Message::encode`: кадаруе цэлае паведамленне DNS і вяртае масіў байтаў
- `Message::encode_with_limit`: кадаруе паведамленне з абмежаваннем па байтах; пры перавышэнні адкочвае бягучы запіс, устаўляе сцяг `TC` і абярэзае наступныя запісы
- `Message::decode`: пасля праверкі даўжыні, бяспекі указнікаў, межаў запісаў усіх секцый і лішніх байтаў у канцы дэкадуе паведамленне ў `Message`
- `encode_tcp_frame`: дадае двухбайтавы прэфікс даўжыні ў вялікім парадку байтаў, адхіляе пустыя і звышдаўжыя паведамленні
- `decode_tcp_frame_len`: зчытвае двухбайтавы прэфікс даўжыні ў вялікім парадку байтаў, адхіляе абразаны прэфікс і нульавую даўжыню
- `hinfo_rfc8482`: стварае загрузку запісу `HINFO` з `CPU`, роўным `RFC8482`, і пустым `OS`

### Дамены і тэкст

- `normalize_name`: праверяе даўжыню метак і поўнага імені, выдаляе адзіночную канчатковую кропку і пераводзіць у ASCII-малыя літары; для кораня вяртае пустой радок
- `reverse_owner_key`: выводзіць байты ASCII-малых літар у адваротным парадку метак, падзеленыя і завяршаныя `\0`; для кораня вяртае пустой масіў байтаў
- `encode_txt`: расшчапляе байтавы зрэз любой даўжыні на некалькі сегментаў з прэфіксамі даўжыні і запісвае іх у буфер; пры пустым уваходзе запісвае адзін нулявы байт
- `decode_txt`: зчытвае паслядоўныя сегменты сімвалаў і без страт злучае іх у масіў байтаў

### Канстанты і тыпы

- Канстанты пратаколу: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN`, а таксама сцягі загаловака паведамлення `FLAG_*`
- Пералічальныя тыпы: `QType`, `RCode`, `RData`, `Error`
- Структуры: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
