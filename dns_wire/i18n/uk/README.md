# Кодування та декодування формату DNS-повідомлень

Бібліотека кодування та декодування DNS-повідомлень для середовища `no_std`, що залежить від `alloc`, але не залежить від `serde` та регулярних виразів. Покриває заголовок повідомлення, секцію питань, ресурсні записи, стиснення доменних імен, розбиття наддовгих текстів та кадри з префіксом довжини TCP, а на етапі декодування суворо обмежує кількість і напрямок переходів за вказівниками стиснення.

## Можливості

- Повна підтримка типів `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` та невідомого типу `Raw`
- Вбудована таблиця стиснення з фіксованим обсягом стека для кодування доменних імен, без потреби у хеш-таблиці на купі; для доменних імен-цілей у записах `SRV` стиснення вимкнено відповідно до RFC 2782
- Декодування доменних імен вимагає, щоб вказівники стиснення строго вказували вперед; відхиляються переходи назад, самореференції, цикли, перевищення ліміту переходів, наддовгі мітки та наддовгі повні імена
- Наддовгі `TXT` автоматично розбиваються на сегменти за лімітом символів під час кодування та без втрат з'єднуються під час декодування, що забезпечує пряму підтримку записів з відкритими ключами RSA-2048
- `encode_with_limit` у разі перевищення ліміту автоматично відкочує неповний запис, встановлює прапор `TC` та оновлює лічильники сегментів
- Надає `reverse_owner_key` для зворотного малереєстрового ключа та `normalize_name` для нормалізації імен, полегшуючи впорядковане зберігання ключ-значення та відкат до префіксів із підстановчими знаками
- Надає `hinfo_rfc8482` для допоміжного створення записів, а також кодування й декодування кадрів із префіксом довжини TCP

## Використання

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Нормалізація доменного імені та створення зворотного ключа
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Створення заголовка повідомлення-відповіді
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Автоматичне сегментування й кодування наддовгого TXT із HINFO за RFC 8482 та EDNS0 OPT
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

  // Кодування, декодування та інкапсуляція в TCP-кадри
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Обмеження довжини повідомлення та автоматична встановлення TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Опис інтерфейсів

### Повідомлення та кадри

- `Message::encode`: кодує повне DNS-повідомлення й повертає масив байтів
- `Message::encode_with_limit`: кодує повідомлення з урахуванням байтового ліміту; у разі перевищення відкочує поточний запис, встановлює `TC` та обрізає наступні записи
- `Message::decode`: перевіряє довжину, безпеку вказівників, межі всіх сегментів записів і залишкові байти, після чого декодує дані в `Message`
- `encode_tcp_frame`: додає двобайтовий великобайтовий префікс довжини та відхиляє порожні або наддовгі повідомлення
- `decode_tcp_frame_len`: зчитує двобайтовий великобайтовий префікс довжини та відхиляє обрізаний префікс або нульову довжину
- `hinfo_rfc8482`: створює навантаження запису `HINFO` із `CPU` рівним `RFC8482` та порожнім `OS`

### Доменні імена та текст

- `normalize_name`: перевіряє довжину міток та повного імені, видаляє єдину фінальну крапку й переводить у все в ASCII-нижній регістр; для кореневого домену повертає порожній рядок
- `reverse_owner_key`: виводить байти ASCII-нижнього регістру в зворотному порядку за мітками, розділяючи їх символом `\0` і завершуючи ним; для кореневого домену повертає порожній масив байтів
- `encode_txt`: розбиває байтовий зріз довільної довжини на кілька сегментів із префіксами довжини та записує їх у буфер; порожній вхід записується як один нульовий байт
- `decode_txt`: зчитує послідовні сегменти символів і без втрат з'єднує їх у масив байтів

### Константи та типи

- Константи протоколу: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` та прапори заголовка `FLAG_*`
- Переліки: `QType`, `RCode`, `RData`, `Error`
- Структури: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
