# DNS-wire-format codering en decodering

Een bibliotheek voor het coderen en decoderen van DNS-pakketten in de `no_std`-omgeving, afhankelijk van `alloc`, zonder `serde` of reguliere expressies. Dekt berichtkoppen, vraagsecties, resource records, domeinnaamcompressie, segmentatie van zeer lange teksten en TCP-frames met een lengteprefix; tijdens het decoderen wordt het aantal en de richting van compressietekensprongen strikt beperkt.

## Kenmerken

- Volledige ondersteuning voor `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` en onbekende typen als `Raw`
- De domeinnaamcodering bevat een ingebouwde compressietabel met vaste stackcapaciteit, zonder hash-tabel op de heap; conform RFC 2782 wordt compressie voor doeldomeinnamen in `SRV`-records uitgeschakeld
- Bij het decoderen van domeinnamen moeten compressietekens strikt naar een lagere offset wijzen; sprongen naar een hogere offset, zelfverwijzingen, lussen, te veel sprongen, te lange labels en te lange volledige namen worden geweigerd
- Zeer lange `TXT`-records worden automatisch opgesplitst in segmenten volgens de maximale segmentgrootte gecodeerd; bij het decoderen worden ze zonder verlies samengevoegd, waardoor records met een RSA-2048-publieke sleutel direct worden ondersteund
- `encode_with_limit` rolt bij overschrijding van de limiet onvolledige records automatisch terug, stelt de `TC`-vlag in en werkt de segmenttellingen bij
- Biedt `reverse_owner_key` voor omgekeerd geschreven kleine-letters sleutels en `normalize_name` voor normalisatie, wat geordende sleutel-waardeopslag en terugval op wildcard-prefixen vergemakkelijkt
- Biedt `hinfo_rfc8482` voor het construeren van HINFO-records en codering/decodering van TCP-frames met een lengteprefix

## Gebruik

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalisatie van domeinnamen en generatie van omgekeerde sleutels
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Constructie van de antwoordberichtkop
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Automatische segmentatie en codering van zeer lange TXT-records, inclusief RFC 8482 HINFO en EDNS0 OPT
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

  // Codering, decodering en TCP-frameinkapseling
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Beperking van de pakketlengte en automatisch instellen van TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Interfacebeschrijving

### Berichten en frames

- `Message::encode`: codeert een volledig DNS-bericht en geeft een byte-array terug
- `Message::encode_with_limit`: codeert binnen een byte-limiet; bij overschrijding wordt het huidige record teruggedraaid, wordt `TC` ingesteld en worden opvolgende records afgekapt
- `Message::decode`: valideert de lengte, de veiligheid van compressietekens, de grenzen van records per sectie en eventuele resterende bytes, en decodeert daarna tot een `Message`
- `encode_tcp_frame`: voegt een big-endian lengteprefix van twee bytes toe en weigert lege of te lange berichten
- `decode_tcp_frame_len`: leest een big-endian lengteprefix van twee bytes en weigert onvolledige prefixes en een lengte van nul
- `hinfo_rfc8482`: construeert de payload van een `HINFO`-record met `CPU` gelijk aan `RFC8482` en een lege `OS`

### Domeinnamen en teksten

- `normalize_name`: valideert de lengte van labels en volledige namen, verwijdert een enkele eindpunt en zet alles om naar kleine ASCII-letters; de rootdomeinnaam wordt als lege string geretourneerd
- `reverse_owner_key`: geeft de ASCII-kleine letters van de labels in omgekeerde volgorde weer, gescheiden en afgesloten met `\0`; de rootdomeinnaam wordt als lege byte-array geretourneerd
- `encode_txt`: splitst een byte-slice van willekeurige lengte op in meerdere tekensegmenten met een lengteprefix en schrijft ze naar een buffer; lege invoer wordt geschreven als één nulbyte
- `decode_txt`: leest opeenvolgende tekensegmenten en voegt ze zonder verlies samen tot een byte-array

### Constanten en typen

- Protocolconstanten: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` en de berichtkopvlaggen `FLAG_*`
- Enumeratietypen: `QType`, `RCode`, `RData`, `Error`
- Structures: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
