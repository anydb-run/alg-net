# DNS хабарламасының жолдық форматын кодтау және декодтау

`no_std` ортасына арналған DNS хабарламаларын кодтау және декодтау кітапханасы, `alloc`-қа тәуелді, бірақ `serde` мен регулярлық өрнектерге тәуелді емес. Хабарлама басқаласын, сұрау бөлігін, ресурстық жазбаларды, домен атауларын сығып қоюды, аса ұзын мәтіндерді бөліктерге бөлуді және TCP ұзындығының префикстік фреймдерін қамтиды; сонымен қатар декодтау кезінде сығып қою нұсқаушыларының секіру саны мен бағыты қатаң шектеледі.

## Ерекшеліктері

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` және белгісіз `Raw` түрлерін толық қолдайды
- Домен атауларын кодтау кезінде қатты бафтық иірім қатартас сыйымдылығындағы сығып қою кестесі ішкі түрде қолданылады, сондықтан кучадағы хеш-кесте қажет емес; бұдан өзге, RFC 2782 талаптарына сәйкес `SRV` жазбаларындағы мақсатты домен атауларын сығып қою өшірілген
- Домен атауларын декодтау кезінде сығып қою нұсқаушыларының тек алға қарай сілтеуі міндетті: артқа секіру, өзіне сілтеме, цикл, шектен тыс секіру саны, аса ұзын белгілер мен аса ұзын толық атаулар қабылданбайды
- Аса ұзын `TXT` жазбалары таңбалық бөліктің ең үлкен өлшеміне қарай автоматты түрде бөлініп кодталады, ал декодтау кезінде зақымсыз біріктіріледі, бұл RSA-2048 ашық кілттері сияқты жазбаларды тікелей қолдауға мүмкіндік береді
- `encode_with_limit` шектен асқанда толық емес жазбаларды автоматты түрде кері қайтарып, `TC` белгісін қойып, әр сегменттің санағын жаңартады
- `reverse_owner_key` (кері реттегі кіші әріпті кілт) мен `normalize_name` (біріздендіру) функцияларын ұсынады; реттелген кілт-мәнді сақтау мен жабдықтаушы префиксті кері іздеуге ыңғайлы
- `hinfo_rfc8482` көмекші құрылымы мен TCP ұзындық префиксі фреймдерін кодтау/декодтау мүмкіндігін ұсынады

## Қолдану

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Домен атауын біріздендіру және кері ретті кілт жасау
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Жауап хабарламасының басын құру
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Ұзын TXT жазбаларын автоматты түрде бөліп кодтау, RFC 8482 HINFO мен EDNS0 OPT қосылады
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

  // Кодтау/декодтау және TCP фреймдерін қаптау
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Хабарлама ұзындығын шектеу және TC белгісін автоматты түрде қою
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Интерфейс сипаттамасы

### Хабарламалар мен фреймдер

- `Message::encode`: толық DNS хабарламасын кодтап, байт массивін қайтарады
- `Message::encode_with_limit`: байт жоғарғы шегіне сәйкес кодтайды; шектен асқанда ағымдағы жазбаны кері қайтарып, `TC` белгісін қойып, кейінгі жазбаларды қысқартады
- `Message::decode`: ұзындықты, нұсқауыш қауіпсіздігін, әр сегменттің жазба шекараларын және соңғы байттарды тексерген соң `Message` нысанына декодтайды
- `encode_tcp_frame`: екі байтты үлкен-эндіан ұзындық префиксін қосады; бос және тым ұзын хабарламаларды қабылдамайды
- `decode_tcp_frame_len`: екі байтты үлкен-эндіан ұзындық префиксін оқиды; кесілген префикстер мен нөл ұзындықты қабылдамайды
- `hinfo_rfc8482`: `CPU` мәні `RFC8482`, `OS` мәні бос болатын `HINFO` жазбасының жүгін құрастырады

### Домен атаулары мен мәтіндер

- `normalize_name`: тегтер мен толық атаудың ұзындығын тексеріп, соңғы бір нүктені алып тастайды және ASCII кіші әріптеріне ауыстырады; түбір домені үшін бос жолды қайтарады
- `reverse_owner_key`: тегтерді кері ретпен ASCII кіші әріп байттары ретінде шығарып, `\0` арқылы бөледі және соңына `\0` қояды; түбір домені үшін бос байт массивін қайтарады
- `encode_txt`: кез келген ұзындықтағы байттар тізбегін ұзындық префиксі бар таңба сегменттеріне бөліп, буферге жазып шығады; бос кіріс үшін бір нөл байтын жазып шығады
- `decode_txt`: өзегі таңба сегменттерін оқып, оларды дерек жоғалтпай байт массивіне біріктіреді

### Тұрақтылар мен типтер

- Протокол тұрақтылары: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` және хабарлама басындағы белгілер `FLAG_*`
- Түрліктер: `QType`, `RCode`, `RData`, `Error`
- Құрылымдар: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
