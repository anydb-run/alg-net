# Kodkirin û vekodkirina forma xêzî ya peyamên DNS

Pirtûkxaneya kodkirin û vekodkirina peyamên DNS ji bo jîngeha `no_std`; bi `alloc` ve girêdayî ye, lê bi `serde` û îfadeyên nêzîk-çêtir ve ne girêdayî ye. Serê peyamê, beşa pirsan, tomarkirina daneyên çavkaniyê, kompresyona navên domainê, parçekirina nivîsên pirdirêj û çarçoveyên pêşpêvekirina dirêjahiya TCP vedihewîne; di qonaxa vekodkirinê de jî hejmara û arasteya bazdanên kompresyonê bi tundî sînordar dike.

## Taybetmendî

- Piştgiriya temam ji bo `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` û cureyê nenas `Raw`
- Di kodkirina navên domainê de tabloyeke kompresyonê ya bi kapasîteya sabît a di stakê de heye; hewcedariya bi tabloyeke heşkirî ya li ser heapê tune ye, û li gorî RFC 2782 kompresyona navê domainê yê armancê di `SRV` de tê qedexekirin
- Di vekodkirina navên domainê de bazdanên kompresyonê neçar in bi tundî ber bi pêş ve vegerin; bazdana ber bi paş ve, xwe-referans, çerx, zêdebûna hejmara gavên destûrdayî, etîketên pirdirêj û navên tevahî yên pirdirêj tên redkirin
- `TXT`-yên pirdirêj bi awayekî xweber li gorî sînorê her parçeyê karakteran tên parçekirin û kodkirin; di vekodkirinê de bêwindahî tên girêdan û rasterast piştgirî didin tomarkirinên wekî mifteyên giştî yên RSA-2048
- `encode_with_limit` dema sînor tê derbaskirin, tomarkirina nîvtemam bi awayekî xweber paşve dixe, nîşana `TC` datîne û hejmarên her parçeyê nûve dike
- `reverse_owner_key` ji bo mifteyên biçûk-kertkirî yên berevajîkirî û `normalize_name` ji bo fonksiyona standardkirinê peyda dike; ev ji bo hilanîna nirx-mifteyên rêzkirî û vegera paşîn a pêşgirên wildcardan hêsan e
- `hinfo_rfc8482` ji bo avakirina alîkar û kodkirin û vekodkirina çarçoveyên pêşpêvekirina dirêjahiya TCP peyda dike

## Bikaranîn

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Standardkirina navê domainê û çêkirina mifteyên berevajîkirî
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Avakirina serê peyama bersivê
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Kodkirina xweber a parçeyên TXT-ya pirdirêj, bi HINFO-ya RFC 8482 û EDNS0 OPT re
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

  // Kodkirin, vekodkirin û pakêtkirina çarçoveyên TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Sînordarkirina dirêjahiya paketê û danîna xweber a nîşana TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Şîroveya navgînên API

### Peyam û çarçove

- `Message::encode`: peyama DNS-ya temam kod dike û rêzeke byteyan vedigere
- `Message::encode_with_limit`: li gorî sînorê byteyan kod dike; dema sînor tê derbaskirin, tomarkirina heyî paşve dixe, nîşana `TC` datîne û tomarkirinên paşîn qut dike
- `Message::decode`: dirêjahî, ewlehiya bazdanan, sînorên her tomarkirinê û byteyên mayî kontrol dike, paşê wekî `Message` vedikole
- `encode_tcp_frame`: pêşpêvekirineke dirêjahiya big-endian a du-bytean lê zêde dike; peyamên vala û peyamên pirdirêj red dike
- `decode_tcp_frame_len`: pêşpêvekirineke dirêjahiya big-endian a du-bytean dixwîne; pêşpêvekirinên qutkirî û dirêjahiya sifirê red dike
- `hinfo_rfc8482`: barê tomarkirina `HINFO`-yê ava dike ku `CPU`-ya wê `RFC8482` û `OS`-a wê vala ye

### Navên domainê û nivîs

- `normalize_name`: dirêjahiya etîketan û navê tevahî kontrol dike, xalê dawî yê tenê radike û wan vediguherîne biçûk-kertkirina ASCII; ji bo navê domainê yê kokê rêzikeke vala vedigere
- `reverse_owner_key`: li gorî berevajîkirina etîketan byteyên biçûk-kertkirî yên ASCII derdixe û wan bi `\0` veqetîne û bi wê biqedîne; ji bo navê domainê yê kokê rêzeke byteyên vala vedigere
- `encode_txt`: her parçeyeke byteyan a bi her dirêjahî dabeş dike di gelek parçeyên karakteran ên bi pêşpêvekirina dirêjahiyê de û wan di bufferê de dinivîse; têketina vala yek byteya sifirê dinivîse
- `decode_txt`: parçeyên karakteran ên li pey hev dixwîne û bêwindahî wan dike rêzeke byteyan

### Sabît û cure

- Sabîtên protokolê: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` û nîşaneyên serê peyamê `FLAG_*`
- Cureyên enumerasyonê: `QType`, `RCode`, `RData`, `Error`
- Struktûr: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
