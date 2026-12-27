# Кодирање и декодирање формата на жици DNS порука

Библиотека за кодирање и декодирање DNS порука у `no_std` окружењу, са зависношћу од `alloc`, без `serde` и регуларних израза. Обухвата заглавље поруке, секцију питања, записе ресурса, компресију домена, сегментацију дугачких текстуалних података и оквире са префиксом дужине за TCP, уз строга ограничења броја и смера скокова компресионих показивача у фази декодирања.

## Карактеристике

- Пуну подршку за `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` и непознати тип `Raw`
- Уграђена табела за компресију домена са фиксном величином стека, без хеш-табеле на хепу; компресија је онемогућена за циљне домени `SRV` у складу са RFC 2782
- Декодирање домена обавезује комприсионе показиваче да строго указују напред; одбијају се скокови уназад, самореференције, циклуси, прелазак граничног броја скокова, прекомерно дуге ознаке и прекомерно дуга пуна имена
- Прегомерно дугачки записи `TXT` аутоматски се деле на сегменте у складу са горњом границом дужине карактера и кодирају; декодирање их безгубитно споја, што директно подржава записе са RSA-2048 јавним кључевима
- При превазилажењу ограничења, `encode_with_limit` аутоматски враћа непотпуна записе, поставља ознаку `TC` и ажурира бројаче свих сегмената
- Функције `reverse_owner_key` (обрнути кључ малим словима) и `normalize_name` (нормализација) олакшавају уређено чување кључ-вредности и повлачење на префиксе са маскама
- Помоћна функција `hinfo_rfc8482` за конструисање записа и кодирање/декодирање оквира са префиксом дужине за TCP

## Употреба

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Нормализација домена и генерисање обрнутих кључева
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Конструисање заглавља одговорне поруке
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Аутоматска сегментација и кодирање дугачког TXT-а, уз RFC 8482 HINFO и EDNS0 OPT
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

  // Кодирање/декодирање и спаковање у TCP оквире
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Ограничавање дужине поруке и аутоматско постављање ознаке TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Опис интерфејса

### Поруке и оквири

- `Message::encode`: кодира целу DNS поруку и враћа низ бајтова
- `Message::encode_with_limit`: кодира поруку до задате горње границе у бајтовима; при превазилажењу враћа тренутни запис, поставља `TC` и одсеца наредне записе
- `Message::decode`: након провере дужине, безбедности показивача, граница записа и додатних бајтова, декодира поруку у `Message`
- `encode_tcp_frame`: додаје двобајтни префикс дужине у великом ендијанском реду, одбацује празне и прекомерно дугачке поруке
- `decode_tcp_frame_len`: чита двобајтни префикс дужине у великом ендијанском реду, одбацује скраћене префиксе и нулту дужину
- `hinfo_rfc8482`: конструише тело `HINFO` записа са `CPU` = `RFC8482` и празним `OS`

### Домени и текст

- `normalize_name`: проверава дужину ознака и пуног имена, уклања један завршни тачку и претвара у ASCII мала слова; коренски домен враћа празан низ
- `reverse_owner_key`: исписује ASCII мала слова ознака у обрнутом редоследу, раздвојена и завршена са `\0`; коренски домен враћа празан низ бајтова
- `encode_txt`: дели бајтовски сечак произвољне дужине на више сегмената са префиксом дужине и уписује их у бафер; празан улаз уписује један нулти бајт
- `decode_txt`: чита узастопне сегменте и безгубитно их споја у низ бајтова

### Константе и типови

- Протоколне константе: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` и ознаке заглавља `FLAG_*`
- Енумеративни типови: `QType`, `RCode`, `RData`, `Error`
- Структуре: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
