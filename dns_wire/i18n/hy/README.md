# DNS պարբերակի գծային ձևաչափի կոդավորում և ապակոդավորում

`no_std` միջավայրի DNS պարբերակների կոդավորման և ապակոդավորման գրադարանը կախված է `alloc`-ից, սակայն չի կախվում `serde`-ից ու կանոնավոր արտահայտություններից։ Այն ընդգրկում է գլխավորակը, հարցերի հատվածը, ռեսուրսային գրառումները, դոմենների սեղմումը, գերերկար տեքստի բաժանումը և TCP երկարության նախածանցով կադրերը՝ ապակոդավորման փուլում խիստ սահմանափակելով սեղմման ցուցիչների ցատկերի թիվն ու ուղղությունը։

## Հնարավորություններ

- Լիարժեք աջակցում է `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` և անհայտ տիպի `Raw` գրառումներին
- Դոմենների կոդավորման համար ներկառուցված է կայուն կուտակային տարողությամբ սեղմման աղյուսակ, որը չի պահանջում կուտակման հաշվիչ աղյուսակ, իսկ `SRV`-ի թիրախային դոմենների համար սեղմումն անջատված է՝ RFC 2782-ի համաձայն
- Դոմենների ապակոդավորման ժամանակ սեղմման ցուցիչները պարտադիր պետք է խիստ ուղղված լինեն դեպի առաջ՝ մերժելով հետընթաց ցատկերը, ինքնակարոճումը, ցիկլերը, սահմանազանց ցատկերի թիվը, գերերկար պիտակներն ու գերերկար ամբողջական անունները
- Գերերկար `TXT` գրառումներն ինքնաբերաբար կոդավորվում են՝ բաժանվելով նիշերի հատվածների՝ սահմանված առավելագույնի համաձայն, իսկ ապակոդավորման ժամանակ վերամիավորվում են առանց տվյալների կորստի՝ անմիջապես աջակցելով RSA-2048 հանրային բանալիների գրառումներին
- `encode_with_limit`-ը սահմանափակումը գերազանցելու դեպքում ինքնաբերաբար հետ է շրջում անավարտ գրառումները, դնում `TC` նշանակիչը և թարմացնում յուրաքանչյուր հատվածի հաշվիչը
- Տրամադրում է `reverse_owner_key`՝ պիտակները հակառակ հերթականությամբ փոխակերպող փոքրատառ բանալու ֆունկցիան և `normalize_name`՝ անունները նորմալացնող ֆունկցիան՝ հեշտացնելով կարգավորվող բանալի-արժեքային պահպանումն ու կոշտ նշանով նախածանցների հետագա փնտրումը
- Տրամադրում է `hinfo_rfc8482` օգնական ֆունկցիան կառուցման համար, ինչպես նաև TCP երկարության նախածանցով կադրերի կոդավորման և ապակոդավորման գործառույթները

## Օգտագործում

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Դոմենի նորմալացում և հակառակ հերթականությամբ բանալու ստեղծում
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Ի պատասխան պարբերակի գլխավորակի կառուցում
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Գերերկար TXT-ի ինքնաբերական հատվածավորմամբ կոդավորում՝ RFC 8482 HINFO-ի և EDNS0 OPT-ի հետ միասին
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

  // Կոդավորում, ապակոդավորում և TCP կադրավորում
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Պարբերակի երկարության սահմանափակում և TC նշանակիչի ինքնաբերական դնում
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Միջերեսի նկարագրություն

### Պարբերակներ և կադրեր

- `Message::encode`՝ կոդավորում է ամբողջական DNS պարբերակը և վերադարձնում բայթերի շարք
- `Message::encode_with_limit`՝ կոդավորում է պարբերակը՝ հետևելով բայթերի առավելագույն երկարությանը. սահմանափակումը գերազանցելու դեպքում հետ է շրջում ընթացիկ գրառումը, դնում `TC` նշանակիչը և կրճատում հաջորդող գրառումները
- `Message::decode`՝ ստուգում է երկարությունը, ցուցիչների անվտանգությունը, յուրաքանչյուր գրառման սահմանները և հետնամասային բայթերը, ապա ապակոդավորում այն դեպի `Message`
- `encode_tcp_frame`՝ ավելացնում է երկբայթ մեծավերջին երկարության նախածանց և մերժում դատարկ կամ գերերկար պարբերակները
- `decode_tcp_frame_len`՝ կարդում է երկբայթ մեծավերջին երկարության նախածանցը և մերժում կիսատված նախածանցներն ու զրոյական երկարությունը
- `hinfo_rfc8482`՝ կառուցում է `HINFO` գրառման բեռը, որի `CPU`-ն `RFC8482` է, իսկ `OS`-ը՝ դատարկ

### Դոմեններ և տեքստ

- `normalize_name`՝ ստուգում է պիտակների և ամբողջական անվան երկարությունները, հեռացնում վերջում գտնվող մեկ կետը և փոխակերպում ASCII փոքրատառերի. արմատային դոմենի դեպքում վերադարձնում է դատարկ շարք
- `reverse_owner_key`՝ պիտակները հակառակ հերթականությամբ վերածում է ASCII փոքրատառ բայթերի և դրանք բաժանում
- `encode_txt`՝ ցանկացած երկարությամբ բայթերի սլայսը բաժանում է երկարությամբ նախածանց ունեցող բազմաթիվ տառային հատվածների և գրում բուֆեր, դատարկ մուտքի դեպքում գրում է մեկ զրոյական բայթ
- `decode_txt`՝ կարդում է շարունակական տառային հատվածները և առանց կորուստների միացնում դրանք բայթերի զանգվածի մեջ

### Հաստատուններ և տիպեր

- Արձանագրի հաստատուններ՝ `HEADER_LEN`、`EDNS_UDP_MAX`、`MAX_LABEL_LEN`、`MAX_NAME_LEN`、`MAX_PTR_JUMP`、`CLASS_IN` և հաղորդագրության վերադիրի դրոշմանիշեր `FLAG_*`
- Էնում տիպեր՝ `QType`、`RCode`、`RData`、`Error`
- Կառուցվածքներ՝ `Header`、`Question`、`ResourceRecord`、`EdnsOpt`、`Message`
