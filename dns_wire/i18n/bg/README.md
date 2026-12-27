# Кодироване и декодиране на формата на DNS пакетите

`no_std` библиотека за кодиране и декодиране на DNS пакети, зависеща от `alloc`, но не и от `serde` и регулярни изрази. Покрива заглавката, секцията с въпроси, ресурсните записи, компресията на домейн имена, разделянето на прекалено дълги текстови стойности и кадрите с префикс за дължина на TCP, като на етапа на декодиране строго ограничава броя и посоката на прескачане на компресиращите показатели.

## Характеристики

- Пълна поддръжка на `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` и неизвестния тип `Raw`
- Кодирането на домейн имена използва вградена таблица за компресия с фиксиран размер на стека, без нужда от хештаблица в купчината, а за целевите домейн имена на `SRV` компресията е забранена съгласно RFC 2782
- Декодирането на домейн имена принудително изисква компресиращите показатели да сочат строго напред, като отхвърля прескачания назад, самопозовавания, цикли, прекомерен брой прескачания, прекалено дълги етикети и прекалено дълги пълни имена
- Прекалено дългите `TXT` стойности се разделят автоматично на сегменти според максималния брой знаци при кодиране, а при декодиране се съединяват без загуба на данни, което директно поддържа записи с публични ключове RSA-2048
- `encode_with_limit` при достигане на лимита автоматично отменя непълния запис, задава флага `TC` и актуализира броя на сегментите
- Предоставя `reverse_owner_key` за обратно подредени ключове с малки букви и `normalize_name` за нормализиране на имена, улесняващи съхраняването в подреден ключ-стойност и връщането към шаблонни префикси
- Предоставя `hinfo_rfc8482` за помощно конструиране и кодиране/декодиране на кадри с префикс за дължина на TCP

## Използване

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Нормализиране на домейн имена и генериране на обратно подредени ключове
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Конструиране на заглавката на отговора
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Автоматично разделяне и кодиране на прекалено дълги TXT стойности, заедно с RFC 8482 HINFO и EDNS0 OPT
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

  // Кодиране/декодиране и опаковане в TCP кадри
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Ограничаване на размера на пакета и автоматично задаване на TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Описание на интерфейса

### Пакети и кадри

- `Message::encode`: Кодиране на пълен DNS пакет и връщане на масив от байтове
- `Message::encode_with_limit`: Кодиране според зададения лимит в байтове; при превишаване отменя текущия запис, задава `TC` и отсича следващите записи
- `Message::decode`: След проверка на дължината, безопасността на показателите, границите между записите и допълнителните байтове декодира в `Message`
- `encode_tcp_frame`: Добавя двубайтовия префикс за дължина в големия край и отхвърля празни или прекалено дълги пакети
- `decode_tcp_frame_len`: Чете двубайтовия префикс за дължина в големия край и отхвърля отсечения префикс или нулева дължина
- `hinfo_rfc8482`: Конструиране на полезния товар на `HINFO` запис с `CPU` на стойност `RFC8482` и празен `OS`

### Домейн имена и текст

- `normalize_name`: Проверка на дължините на етикетите и пълното име, премахване на единичната крайна точка и преобразуване в ASCII с малки букви; за кореновото домейн име връща празен низ
- `reverse_owner_key`: Извеждане на байтовете в ASCII с малки букви в обратен ред по етикети, разделени и завършващи с `\0`; за кореновото домейн име връща празен масив от байтове
- `encode_txt`: Разделя произволен байтов срез на множество сегменти със знаци и префикс за дължина и записва всеки в буфера; при празен вход записва един нулев байт
- `decode_txt`: Чете последователните сегменти със знаци и ги съединява без загуба на данни в масив от байтове

### Константи и типове

- Константи на протокола: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` и флагите в заглавката `FLAG_*`
- Перечисляеми типове: `QType`, `RCode`, `RData`, `Error`
- Структури: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
