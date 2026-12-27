# Кодирање и декодирање на линискиот формат на DNS-пакети

Библиотека за кодирање и декодирање на DNS-пакети во `no_std` средина, со зависност од `alloc`, без `serde` и регуларни изрази. Покрива заглавја, секции со прашања, ресурсни записи, компресија на домени, фрагментација на прекумерно долги текстови и TCP-рамки со префикс за должина, при што во фаза на декодирање строго ги ограничува бројот и насоката на скоковите на компресионите показатели.

## Карактеристики

- Целосна поддршка за `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` и непознат тип `Raw`
- Кодирањето на домени вклучува вградена табела за компресија со фиксен стек, без потреба од хеш-табела на купот, а според RFC 2782 компресијата е исклучена за доменот на целта во `SRV`
- Декодирањето на домени наложува компресионите показатели да упатуваат строго наназад, ги одбива скоковите напред, само-пресокот, циклусите, прекумерниот број скокови, прекумерните ознаки и прекумерните целосни имиња
- Прекумерно долгите `TXT` автоматски се делиат на сегменти според максималната должина при кодирањето, а при декодирањето се спојуваат без загуба, директно овозможувајќи записи од типот RSA-2048 јавни клучеви
- `encode_with_limit` автоматски го враќа нецелосниот запис при надминување на лимитот, го поставува знаменцето `TC` и ги ажурира бројачите на сите сегменти
- Обезбедува `reverse_owner_key` за клуч во обратен редослед со мали букви и `normalize_name` за нормализација, што олеснува подредено складирање на клучеви-вредности и враќање кон префикси со жолени знаци
- Обезбедува `hinfo_rfc8482` за помошно конструирање и кодирање/декодирање на TCP-рамки со префикс за должина

## Употреба

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Нормализација на доменот и генерирање клуч во обратен редослед
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Конструирање на заглавјето на одговорниот пакет
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Автоматско сегментирање и кодирање на прекумерно долг TXT, заедно со RFC 8482 HINFO и EDNS0 OPT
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

  // Кодирање, декодирање и обвивање во TCP-рамки
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Ограничување на должината на пакетот и автоматско поставување на TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Опис на интерфејсот

### Пакети и рамки

- `Message::encode`: кодира целосен DNS-пакет и враќа низа од бајти
- `Message::encode_with_limit`: кодира според зададена горна граница во бајти; при надминување го враќа тековниот запис, го поставува `TC` и ги скратува следните записи
- `Message::decode`: по проверка на должината, безбедноста на показателите, границите на записите во секите и придружните бајти, декодира во `Message`
- `encode_tcp_frame`: додава двабајтен big-endian префикс за должина, ги одбива празните и прекумерните пакети
- `decode_tcp_frame_len`: чита двабајтен big-endian префикс за должина, го одбива скратениот префикс и нултата должина
- `hinfo_rfc8482`: конструира `HINFO` запис со `CPU` поставен на `RFC8482` и празен `OS`

### Домени и текст

- `normalize_name`: ги проверува должините на ознаките и целосното име, го отстранува единечниот завршен точок и претвора во мали ASCII-букви; коренскиот домен враќа празен низ
- `reverse_owner_key`: ги испишува ASCII-буквите во обратен редослед според ознаките, одделени и завршени со `\0`; коренскиот домен враќа празна низа од бајти
- `encode_txt`: ја дели произволна должина на бајтовитеот срез на повеќе сегменти со префикс за должина и ги запишува во бафер; пуст влез запишува еден нулти бајт
- `decode_txt`: ги чита последователните сегменти со знаци и ги спојува без загуба во низа од бајти

### Константи и типови

- Протоколни константи: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` и знаменца во заглавјето `FLAG_*`
- Енумеративни типови: `QType`, `RCode`, `RData`, `Error`
- Структури: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
