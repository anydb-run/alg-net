# DNS pakotņu virknes formāta kodēšana un dekodēšana

`no_std` vides DNS pakotņu kodēšanas un dekodēšanas bibliotēka, kas balstās uz `alloc`, bet neizmanto `serde` vai regulārās izteiksmes. Tā apstrādā galvenes, jautājumu sadaļas, resursierakstus, domēna nosaukumu kompresiju, ļoti garu tekstu sadalīšanu un TCP garuma prefiksa ietvarus, turklāt dekodēšanas laikā stingri ierobežo kompresijas rādītāju lēcienus un to virzienu.

## Iespējas

- Pilnībā atbalsta `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` un nezināmo tipu `Raw`
- Domēna nosaukumu kodēšanā iebūvēta kompresijas tabula ar fiksētu steka ietilpību, kurai nav nepieciešama kaudzē izvietota haštabula; turklāt saskaņā ar RFC 2782 `SRV` mērķa domēna nosaukuma kompresija tiek atspējota
- Domēna nosaukumu dekodēšana piespiedu kārtā prasa, lai kompresijas rādītāji stingri norādītu uz priekšgājējiem; tiek noraidīti lēcieni uz priekšu, pašreferences, cikli, pārmērīgs lēciena skaits, pārāk garas iezīmes un pārāk gari pilnīgie nosaukumi
- Ļoti garus `TXT` ierakstus automātiski kodē, sadalot tos pēc maksimālā simbolu posma garuma; dekodēšanas laikā tie tiek bez zudumiem salikti kopā, nodrošinot tiešu atbalstu RSA-2048 publisko atslēgu tipa ierakstiem
- `encode_with_limit` automātiski atceļ nepabeigtus ierakstus, kad tiek pārsniegts ierobežojums, iestata `TC` karogu un atjaunina katra posma skaitu
- Nodrošina `reverse_owner_key` funkciju, kas ģenerē atgrieztā secībā rakstītas mazos burtos esošas atslēgas, un `normalize_name` normalizācijas funkciju, lai atvieglotu sakārtotu atslēgu un vērtību glabāšanu un atkāpšanos pie aizstājējzīmju prefiksiem
- Nodrošina `hinfo_rfc8482` palīgfunkciju konstrukcijai, kā arī TCP garuma prefiksa ietvaru kodēšanu un dekodēšanu

## Lietošana

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Domēna nosaukuma normalizēšana un atgrieztā secībā rakstītas atslēgas ģenerēšana
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Atbildes galvenes konstruēšana
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Ļoti garu TXT ierakstu automātiska sadalīšana kodēšanas laikā, pievienojot RFC 8482 HINFO un EDNS0 OPT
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

  // Kodēšana, dekodēšana un TCP ietvaru iepakošana
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Pakotnes garuma ierobežošana un automātiska TC karoga iestatīšana
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Saskarnes apraksts

### Pakotnes un ietvari

- `Message::encode`: kodē pilnīgu DNS pakotni un atgriež baitu masīvu
- `Message::encode_with_limit`: kodē pakotni, ievērojot baitu ierobežojumu; ja ierobežojums tiek pārsniegts, atceļ pašreizējo ierakstu, iestata `TC` karogu un apgriež turpmākos ierakstus
- `Message::decode`: pēc garuma, rādītāju drošības, katra ieraksta robežu un papildu baitu pārbaudes dekodē datus par `Message`
- `encode_tcp_frame`: pievieno divu baitu lielā gala secībā rakstītu garuma prefiksu un noraida tukšas vai pārāk garas pakotnes
- `decode_tcp_frame_len`: nolasa divu baitu lielā gala secībā rakstītu garuma prefiksu un noraida nepilnīgus prefiksus vai nulles garuma pakotnes
- `hinfo_rfc8482`: konstruē `HINFO` ieraksta lietderīgo slodzi, kurā `CPU` ir `RFC8482`, bet `OS` ir tukšs

### Domēna nosaukumi un teksts

- `normalize_name`: pārbauda iezīmju un pilnā nosaukuma garumu, noņem vienu pēdējo punktu un pārvērš nosaukumu ASCII mazajos burtos; saknes domēna nosaukumam atgriež tukšu virkni
- `reverse_owner_key`: atgriež ASCII mazos burtos rakstītas iezīmes atgrieztā secībā, kuras nodala un noslēdz ar `\0`; saknes domēna nosaukumam atgriež tukšu baitu masīvu
- `encode_txt`: sadala jebkura garuma baitu griezumu vairākos garuma prefiksā rakstītos simbolu posmos un pieraksta tos buferī; ja ievade ir tukša, pieraksta vienu nulli
- `decode_txt`: nolasā secīgus simbolu posmus un bez zudumiem tos saliek kopā baitu masīvā

### Konstantes un tipi

- Protokola konstantes: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` un galvenes karogi `FLAG_*`
- Enumerāciju tipi: `QType`, `RCode`, `RData`, `Error`
- Struktūras: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
