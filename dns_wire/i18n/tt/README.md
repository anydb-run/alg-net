# DNS-хәбәрләрнең сызык форматын кодлау-декодлау

`no_std` мохитендә эшләүче DNS-хәбәрләр кодлау-декодлау китапханәсе; `alloc`-ка бәйле, ә `serde` һәм регуляр экспрессияләргә таянмый. Хәбәр башы, сорау өлеше, ресурслар теркәүләре, домен кысуы, артык озын текстны өлешләргә бүлү һәм TCP озынлыгы префикслы кадрларны кодрый; декодлау этабында кысу күрсәткечләренең сикерү санына һәм юнәлешенә катгый чикләүләр куя.

## Мөмкинлекләр

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` һәм билгесез типтагы `Raw` теркәүләрен тулысынча хуплый
- Домен кодлауда эчке фиксацияләнгән стек сыйдырышлы кысу таблицасы кулланыла, калкулыктагы хэш-таблица кирәкми; RFC 2782 нигезендә `SRV` максат доменнары өчен кысу тыела
- Домен декодлауда кысу күрсәткечләре катгый рәвештә алга таба кайтырга тиеш; алга сикерү, үзенә сылтамалар, әйләнмәләр, чиктән артык сикерүләр, артык озын тамгалар һәм артык озын тулы исемнәр кабул ителми
- Артык озын `TXT` теркәүләре символ өлешенең максималь озынлыгы буенча автоматик бүленеп кодлана, декодлауда зыянсыз рәвештә яңадан берләштерелә һәм RSA-2048 ачык ачкыч теркәүләрен турыдан-туры хуплый
- `encode_with_limit` чиктән ашканда тулыланмаган теркәүне автоматик кире кайтара, `TC` билгесен куя һәм һәр өлеш саннарын яңарта
- `reverse_owner_key` кире тәртиптәге кечкенә хәрефле ачкыч һәм `normalize_name` бердәйләштерү функциясен тәкъдим итә; алар тәртипләнгән ачкыч-кыйммәт саклау һәм вайлдкард префиксларына кире кайту өчен уңайлы
- `hinfo_rfc8482` ярдәмче функциясе һәм TCP озынлыгы префикслы кадрларны кодлау-декодлау мөмкинлеген бирә

## Куллану

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Домен исемнәрен бердәйләштерү һәм кире тәртиптәге ачкычларны булдыру
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Җавап хәбәре башын төзү
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Артык озын TXT-ны автоматик өлешләргә бүлеп кодлау, RFC 8482 HINFO һәм EDNS0 OPT белән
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

  // Кодлау-декодлау һәм TCP кадрларына урнаштыру
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Хәбәр озынлыгына чикләү кую һәм TC-ны автоматик рәвештә кую
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Интерфейслар аңлатмасы

### Хәбәрләр һәм кадрлар

- `Message::encode`: тулы DNS-хәбәрен кодлап байтлар массивын кайтара
- `Message::encode_with_limit`: байтлар чиге буенча кодлый; чиктән ашканда хәзерге теркәүне кире кайтара, `TC` билгесен куя һәм аннан соңгы теркәүләрне кисә
- `Message::decode`: озынлыкны, күрсәткечләрнең иминлеген, һәр теркәү өлеше чикләрен һәм артта калган байтларны тикшереп `Message` итеп декодлый
- `encode_tcp_frame`: ике байтлы зур-ахыргы озынлык префиксын өсти; буш яки артык озын хәбәрләрне кабул итми
- `decode_tcp_frame_len`: ике байтлы зур-ахыргы озынлык префиксын укый; киселгән префиксларны һәм нуль озынлыгын кабул итми
- `hinfo_rfc8482`: `CPU` — `RFC8482`, `OS` — буш булган `HINFO` теркәүе йөкләмәсен төзи

### Домен исемнәре һәм текст

- `normalize_name`: тамгалар һәм тулы исем озынлыгын тикшерә, соңгы бер ноктаны бетерә һәм ASCII кечкенә хәрефләренә күчерә; тамыр домены буш юл кайтара
- `reverse_owner_key`: тамгаларны кире тәртиптә ASCII кечкенә хәрефле байтлар рәвешендә чыгара, `\0` белән аера һәм соңына `\0` куя; тамыр домены буш байтлар массивы кайтара
- `encode_txt`: теләсә нинди озынлыктагы байтлар слайсын озынлык префикслы символ өлешләренә бүлеп буферга яза; буш керештә бер нуль байты яза
- `decode_txt`: эзлекле символ өлешләрен укый һәм зыянсыз рәвештә байтлар массивына берләштерә

### Константалар һәм типлар

- Протокол константалары: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` һәм хәбәр башы билгеләре `FLAG_*`
- Перечислениеләр: `QType`, `RCode`, `RData`, `Error`
- Структуралар: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
