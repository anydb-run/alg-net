# DNS-boodskaplynformaat-kodeer en -dekoder

’n DNS-boodskapkodeer- en -dekodeerbibliotheek vir `no_std`-omgewings, wat `alloc` benodig maar nie `serde` of reguliere uitdrukkings nie. Dit dek boodskapkoppe, vraagseksies, hulpbronrekords, domeinkompressie, opdeling van buitengewoon lang teks en TCP-lengtevoorvoegselframes, en beperk streng die aantal en rigting van kompressiewysers tydens dekodeer.

## Kenmerke

- Volledige ondersteuning vir `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` en onbekende tipe `Raw`
- Domeinkodering bevat ’n ingeboude kompressietabel met vaste stapelkapasiteit, sonder ’n heaphasj-tabel, en skakel kompressie vir `SRV`-doeldomeine volgens RFC 2782 uit
- Domeindekodeer dwing kompressiewysers om streng vorentoe te verwys en verwerp terugwaartse spronge, selfverwysings, lusse, oorskrydende sprongtalle, buitengewoon lang etikette en buitengewoon lang volle name
- Buitengewoon lang `TXT`-rekords word outomaties volgens die maksimum tekenper segment gekodeer en tydens dekodeer sonder verlies saamgevoeg, wat direk RSA-2048-openbaarsleutelrekords ondersteun
- `encode_with_limit` rol onvolledige rekords outomaties terug wanneer die limiet oorskry word, stel die `TC`-vlag en werk die telling van elke segment by
- Bied `reverse_owner_key` vir omgekeerde, kleinletter-sleutels en `normalize_name` vir normalisering, wat geordende sleutel-waarde-berging en terugval op wildkaartvoorvoegsels vergemaklik
- Bied `hinfo_rfc8482` vir hulpkonstruksie en kodeer/dekodeer van TCP-lengtevoorvoegselframes

## Gebruik

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Domeinnaamnormalisering en omgekeerde sleutelgenerering
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Konstrueer die antwoordboodskapkop
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Kodeer buitengewoon lang TXT outomaties in segmente, met RFC 8482 HINFO en EDNS0 OPT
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

  // Kodeer/dekodeer en verpak in TCP-rame
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Beperk boodskaplengte en stel TC outomaties
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Koppelvlak-opsies

### Boodskappe en rame

- `Message::encode`: kodeer ’n volledige DNS-boodskap en gee die byte-array terug
- `Message::encode_with_limit`: kodeer volgens ’n byte-limiet; rol die huidige rekord terug, stel `TC` en sny vervolgde rekords af wanneer die limiet oorskry word
- `Message::decode`: verifieer lengte, wyserveiligheid, grense tussen rekords en oorblywende bytes, en dekodeer daarna na `Message`
- `encode_tcp_frame`: voeg ’n twee-byte, big-endian-lengtevoorvoegsel by en verwerp leë of buitengewoon lang boodskappe
- `decode_tcp_frame_len`: lees die twee-byte, big-endian-lengtevoorvoegsel en verwerp afgekapte voorvoegsels en ’n lengte van nul
- `hinfo_rfc8482`: konstrueer die lading van ’n `HINFO`-rekord met `CPU` gelyk aan `RFC8482` en `OS` leeg

### Domeine en teks

- `normalize_name`: verifieer etiket- en volle-naamlengtes, verwyder ’n enkele afsluitende punt en skakel na ASCII-kleinletters; die rootdomein lewer ’n leë string
- `reverse_owner_key`: gee ASCII-kleinletterbytes in omgekeerde etiketvolgorde uit, geskei en afgesluit met `\0`; die rootdomein lewer ’n leë byte-array
- `encode_txt`: Verdeel 'n bytestuk van enige lengte in verskeie lengtevoorgevoegde tekensegmente en skryf dit na die buffer; skryf 'n enkele nulbyte vir leë invoer
- `decode_txt`: Lees aaneenlopende tekensegmente en voeg dit sonder verlies saam tot 'n byte-array

### Konstantes en tipes

- Protokolkonstantes: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` en die boodskapkopvlagte `FLAG_*`
- Opnoemtipes: `QType`, `RCode`, `RData`, `Error`
- Strukture: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
