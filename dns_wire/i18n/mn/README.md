# DNS мессежийн шугаман форматаар кодчлол, декодлол

`no_std` орчинд ашиглах DNS мессежийн кодчлол, декодлолын сан, `alloc`-д хамаарна, `serde` болон regex-д хамаарахгүй. Мессежийн толгой, асуултын хэсэг, нөөцийн тэмдэглэл, домэйн нэрийн шахалт, хэт урт текстаг хэсэгчлэн хуваах болон TCP-ийн уртын урьдчилсан тэмдэглэгээтэй фреймийг дэмжинэ, мөн декодлох үед шахалтын заагчийн үсрэлтийн тоо, чиглэлийг хатуу хязгаарлана.

## Онцлог

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` болон мэдэхгүй төрлийн `Raw`-ыг бүрэн дэмжинэ
- Домэйн нэрийн кодчлолд дотоодод тогтмол багтаамжтай шахалтын хүснэгттэй тул хайрцаг дээрх хаш-хүснэгт шаардлагагүй, мөн RFC 2782-д нийцүүлэн `SRV`-ийн зорилтын домэйн нэрийн шахалтыг хориглоно
- Домэйн нэрийн декодлолд шахалтын заагчийг заавал урагш чиглэсэн буцаан заагч байлгахыг шаардана. Урагш үсрэх, өөрийгөө зааглах, тойрог холбоо, хязгаар давсан үсрэлт, хэт урт шошго болон хэт урт бүтэн нэрийг татан буулгана
- Хэт урт `TXT`-ийг тэмдэгтийн хэсгийн дээд хязгаарын дагуу автоматаар хувааж кодчилно. Декодлохдоо алдагдалгүй нэгтгэж, RSA-2048 нийтийн түлхүүрийн төрлийн тэмдэглэлүүдийг шууд дэмжинэ
- `encode_with_limit` нь хязгаар давсан үед бүрэн бус тэмдэглэлийг автоматаар буцаан цуцалж, `TC` тэмдэглэгээг тохируулж, хэсэг бүрийн тоог шинэчилнэ
- `reverse_owner_key` эргүүлэгч бага үсгэн түлхүүр болон `normalize_name` нэгэн хэлбэрт болгох функцийг санал болгож, эрэмбэлэгдсэн түлхүүр-үнэ хадгалах болон домен нэрийн урьдчилсан нэрээс буцах боломжийг бүрдүүлнэ
- `hinfo_rfc8482` туслах байгуулалтын функц болон TCP-ийн уртын урьдчилсан тэмдэглэгээтэй фреймийн кодчлол, декодлолыг санал болгоно

## Ашиглах

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Домэйн нэрийг нэгэн хэлбэрт болгох ба эргүүлэгч бага үсгэн түлхүүр үүсгэх
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Хариу мессежийн толгойг байгуулах
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Хэт урт TXT-ийг автоматаар хэсэгчлэн кодлох, RFC 8482 HINFO болон EDNS0 OPT-ыг хавсаргах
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

  // Кодчлол, декодлол болон TCP фреймд багтаах
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Мессежийн уртыг хязгаарлаж, `TC` тэмдэглэгээг автоматаар тохируулах
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Интерфейсийн тайлбар

### Мессеж ба фрейм

- `Message::encode`: Бүрэн DNS мессежийг кодчилж, байт массив буцаана
- `Message::encode_with_limit`: Байтын дээд хязгаарын дагуу кодчилно. Давсан үед тухайн тэмдэглэлийг буцаан цуцалж, `TC` тэмдэглэгээг тохируулж, дараагийн тэмдэглэлүүдийг тасална
- `Message::decode`: Урт, заагчийн аюулгүй байдал, тэмдэглэл бүрийн хязгаар болон сүүлийн байтуулгаас гаднах байтуулгыг шалгаж, `Message` болгон декодлоно
- `encode_tcp_frame`: Хоёр байтын их эцэгтэй уртын урьдчилсан тэмдэглэгээ нэмнэ. Хоосон мессеж болон хэт урт мессежийг татан буулгана
- `decode_tcp_frame_len`: Хоёр байтын их эцэгтэй уртын урьдчилсан тэмдэглэгээг уншина. Тасарсан урьдчилсан тэмдэглэгээ болон тэг уртыг татан буулгана
- `hinfo_rfc8482`: `CPU` нь `RFC8482`, `OS` нь хоосон `HINFO` тэмдэглэлийн ачааллыг байгуулна

### Домэйн нэр ба текст

- `normalize_name`: Шошго болон бүтэн нэрийн уртыг шалгаж, сүүлийн ганц цэгийг арилгаж, ASCII-ийн бага үсэгт хувиргана. Үндсэн домэйн нэр хоосон тэмдэгт буцаана
- `reverse_owner_key`: Шошгуудыг эргүүлэгч дарааллаар ASCII-ийн бага үсгийн байт болгон гаргаж, `\0`-ээр тусгаарлан сүүлд нь тэмдэглэнэ. Үндсэн домэйн нэр хоосон байт массив буцаана
- `encode_txt`: Дурын урттай байтын хэсгийг уртын урьдчилсан тэмдэглэгээтэй тэмдэгтийн хэд хэдэн хэсэгт хувааж, буферт бичнэ. Хоосон оролтод нэг тэг байт бичнэ
- `decode_txt`: Дараалсан тэмдэгтийн хэсгүүдийг уншиж, алдагдалгүй нэгтгэн байт массив болгоно

### Тогтмол ба төрөл

- Протоколын тогтмолууд: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` болон мессежийн толгойн тэмдэглэгээ `FLAG_*`
- Төрөлжсөн хувилбарууд: `QType`, `RCode`, `RData`, `Error`
- Структурууд: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
