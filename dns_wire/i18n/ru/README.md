# Кодирование и декодирование формата записей DNS на уровне провода

Библиотека кодирования и декодирования записей DNS для среды `no_std`, зависящая от `alloc`, но не от `serde` и регулярных выражений. Покрыты заголовки сообщений, секции вопросов, ресурсные записи, сжатие доменных имён, сегментация сверхдлинных текстов и кадры с префиксом длины TCP; на этапе декодирования строго ограничены количество и направление скачков указателей сжатия.

## Возможности

- Полная поддержка типов `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` и неизвестных типов `Raw`
- Кодирование доменных имён использует встроенную таблицу сжатия с фиксированным объёмом стека, без хеш-таблиц в куче; при этом сжатие целевых доменных имён `SRV` отключено в соответствии с RFC 2782
- Декодирование доменных имён принудительно требует, чтобы указатели сжатия строго указывали вперёд; запрещены скачки назад, самоссылки, циклы, превышение лимита скачков, слишком длинные метки и слишком длинные полные имена
- Сверхдлинные `TXT` автоматически разбиваются на сегменты в соответствии с лимитом символов на сегмент; при декодировании сегменты восстанавливаются без потерь, что позволяет напрямую обрабатывать записи с открытыми ключами RSA-2048
- При превышении лимита `encode_with_limit` автоматически откатывает неполную запись, устанавливает флаг `TC` и обновляет счётчики по всем сегментам
- Предоставляет `reverse_owner_key` для получения обратного ключа в нижнем регистре и `normalize_name` для нормализации имён, что упрощает упорядоченное хранение ключ-значение и откат к подстановочным префиксам
- Предоставляет `hinfo_rfc8482` для вспомогательного создания записей, а также кодирование и декодирование кадров с префиксом длины TCP

## Использование

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Нормализация доменных имён и генерация обратных ключей
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Конструкция заголовка ответного сообщения
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Автоматическое сегментирование и кодирование сверхдлинных TXT, включая HINFO по RFC 8482 и EDNS0 OPT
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

  // Кодирование, декодирование и инкапсуляция в кадры TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Ограничение длины сообщения и автоматическая установка TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Описание интерфейса

### Сообщения и кадры

- `Message::encode`: кодирует полное DNS-сообщение и возвращает массив байтов
- `Message::encode_with_limit`: кодирует в пределах заданного лимита байтов; при превышении лимита откатывает текущую запись, устанавливает флаг `TC` и обрезает последующие записи
- `Message::decode`: проверяет длину, безопасность указателей, границы всех записей и наличие лишних байтов, после чего декодирует данные в `Message`
- `encode_tcp_frame`: добавляет двухбайтовый префикс длины в формате big-endian; запрещает пустые и сверхдлинные сообщения
- `decode_tcp_frame_len`: считывает двухбайтовый префикс длины в формате big-endian; запрещает усечённые префиксы и нулевую длину
- `hinfo_rfc8482`: создаёт полезную нагрузку записи `HINFO` с `CPU`, равным `RFC8482`, и пустым полем `OS`

### Доменные имена и тексты

- `normalize_name`: проверяет длину меток и полного имени, удаляет единственную завершающую точку и преобразует имя в нижний регистр ASCII; для корневого домена возвращает пустую строку
- `reverse_owner_key`: выводит байты ASCII в нижнем регистре в обратном порядке по меткам, разделяя их символом `\0` и завершая им; для корневого домена возвращает пустой массив байтов
- `encode_txt`: разбивает байтовый срез любой длины на несколько сегментов символов с префиксами длины и записывает их в буфер; пустой вход приводит к записи одного нулевого байта
- `decode_txt`: считывает последовательные сегменты символов и восстанавливает их в единый массив байтов без потерь

### Константы и типы

- Константы протокола: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN`, а также флаги заголовка сообщения `FLAG_*`
- Перечисления: `QType`, `RCode`, `RData`, `Error`
- Структуры: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
