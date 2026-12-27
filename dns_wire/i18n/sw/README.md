# Urekebishaji na uundaji wa maumbo ya mistari ya ujumbe wa DNS

Kituo cha urekebishaji na uundaji wa maumbo ya ujumbe wa DNS kwa mazingira ya `no_std`, kinachotegemea `alloc` bila kutegemea `serde` wala misimbo ya kawaida. Kinahusisha kichwa cha ujumbe, sehemu ya maswali, rekodi za rasilimali, ukombozi wa majina ya kikoa, ugawaji wa maandishi marefu na fremu za kiwango cha TCP, huku kikidhibiti kwa ukali idadi ya kuruka na mwelekeo wa viashiria vya ukombozi wakati wa uondoaji wa msimbo.

## Sifa

- Unganisho kamili wa `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` na aina isiyojulikana ya `Raw`
- Ukodishaji wa majina ya kikoa una jedwali la ndani la ukombozi lenye uwezo thabiti wa staki, bila kuhitaji jedwali la hashi kwenye heap, na hukataza ukombozi wa majina ya kikoa yanayolengwa na `SRV` kwa mujibu wa RFC 2782
- Uondoaji wa msimbo wa majina ya kikoa hulazimisha viashiria vya ukombozi kurudi mbele kwa ukali, huku vikikataza kuruka mbele, marejeo ya kujirejelea, mizunguko, idadi ya kuruka inayozidi kikomo, lebo za urefu kupita kiasi na majina kamili marefu kupita kiasi
- `TXT` marefu kupita kiasi hugawanywa kiotomatiki kwa kuzingatia kikomo cha sehemu za herufi wakati wa uundaji, na hupangwa tena bila kupoteza taarifa wakati wa uondoaji, hivyo kuuendeleza moja kwa moja rekodi za aina ya ufunguo wa umma wa RSA-2048
- `encode_with_limit` inarudisha nyuma kiotomatiki rekodi isiyokamilika inapozidi kikomo, huku iweka bendera ya `TC` na kusasisha hesabu za sehemu zote
- Inatoa `reverse_owner_key` ya ufunguo uliopinduliwa na kuandikwa kwa herufi ndogo, pamoja na `normalize_name` ya kufanya jina kuwa sanifu, ili kurahisisha uhifadhi wa thamani za ufunguo kwa mpangilio na kurudi nyuma kwa viambishi vya wild card
- Inatoa `hinfo_rfc8482` ya kusaidia uundaji na urekebishaji wa fremu za kiwango cha TCP

## Matumizi

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Kufanya jina la kikoa kuwa sanifu na kutengeneza ufunguo uliopinduliwa
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Kutengeneza kichwa cha ujumbe wa jibu
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Ugawaji kiotomatiki wa TXT marefu kupita kiasi wakati wa uundaji, pamoja na HINFO ya RFC 8482 na EDNS0 OPT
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

  // Urekebishaji na uundaji wa maumbo pamoja na kufungashia kwa fremu za TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Kujizuia kwa urefu wa ujumbe na kuweka bendera ya TC kiotomatiki
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Maelezo ya kiolesura

### Ujumbe na fremu

- `Message::encode`: Hurekebisha ujumbe kamili wa DNS na kurudisha array ya byte
- `Message::encode_with_limit`: Hurekebisha kwa kuzingatia kikomo cha byte; inapozidi, hurudisha nyuma rekodi ya sasa, iweke bendera ya `TC` na ikate rekodi zinazofuata
- `Message::decode`: Hukagua urefu, usalama wa viashiria, mipaka ya rekodi za sehemu zote na byte zinazofuata, kisha huondoa msimbo na kuunda `Message`
- `encode_tcp_frame`: Hiongeza kiambishi cha urefu cha byte mbili cha mfumo wa big-endian, na hukataza ujumbe tupu na ujumbe marefu kupita kiasi
- `decode_tcp_frame_len`: Hinasili kiambishi cha urefu cha byte mbili cha mfumo wa big-endian, na hukataza kiambishi kilichokatika na urefu wa sifuri
- `hinfo_rfc8482`: Hutengeneza mizigo ya rekodi ya `HINFO` ambapo `CPU` ni `RFC8482` na `OS` ni tupu

### Majina ya kikoa na maandishi

- `normalize_name`: Hukagua urefu wa lebo na jina lote, huondoa nukta moja ya mwisho na kugeuza kuwa herufi ndogo za ASCII; jina la kikoa la mizizi hurudisha mstari mtupu
- `reverse_owner_key`: Hutoa byte za herufi ndogo za ASCII za lebo kwa mpangilio uliopinduliwa, zikiatikwa na `\0` na kumalizika nayo; jina la kikoa la mizizi hurudisha array tupu ya byte
- `encode_txt`: Huguza sehemu yoyote ya byte yenye urefu wowote kuwa sehemu nyingi za herufi zenye kiambishi cha urefu na kuziandika kwenye kioo; ingizo tupu huandikwa kama byte moja ya sifuri
- `decode_txt`: Hinasili sehemu za herufi zinazofuata na kuzipanga tena bila kupoteza taarifa kuwa array ya byte

### Thabiti na aina

- Thabiti za protokol: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` na bendera za kichwa cha ujumbe `FLAG_*`
- Aina za enumeration: `QType`, `RCode`, `RData`, `Error`
- Miundo: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
