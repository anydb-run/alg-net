# Koding og dekoding av DNS-wireformat

Eit bibliotek for koding og dekoding av DNS-pakkar i `no_std`-miljø, som krev `alloc`, men ikkje `serde` eller regulære uttrykk. Dekkjer meldingshovud, spørsmålseksjon, ressurspostar, domenekomprimering, oppdeling av svært lange tekstar og TCP-rammar med lengdeprefiks, og strengt avgrensar talet på hopp og retninga til kompresjonspeikarane under dekoding.

## Funksjonalitet

- Full støtte for `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` og den ukjende typen `Raw`
- Domenekodinga har eit innebygd kompresjonsbord med fast stabelkapasitet, utan behov for ei hashtabell på haugen, og det målet domenenamnet i `SRV`-postar er komprimeringsfri i samsvar med RFC 2782
- Domenedekoding krev at kompresjonspeikarane alltid peikar framover, og avvisar hopp bakover, sjølvreferansar, syklar, for mange hopp, for lange etikettar og for lange heilnamn
- Svært lange `TXT`-postar blir automatisk delte opp i teckensegment etter den maksimale lengda og kodade, og samla taplaust ved dekoding, noko som gjev direkte støtte for postar med RSA-2048-offentlege nøklar
- `encode_with_limit` rullar automatisk tilbake ufullstendige postar når grensa blir overskriden, set `TC`-flagget og oppdaterer teljarane for kvar seksjon
- Tilbyr `reverse_owner_key` for omvendt, småskrive nøklar og `normalize_name` for normalisering, noko som gjer det enklare med ordna nøkkel-verdi-lagring og tilbakeslag for jokerteiknprefiks
- Tilbyr `hinfo_rfc8482` for hjelp til konstruksjon og for koding og dekoding av TCP-rammar med lengdeprefiks

## Bruk

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalisering av domenenamn og generering av omvendte nøklar
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Konstruering av svarmeldingshovud
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Automatisk oppdeling og koding av svært lange TXT-postar, med RFC 8482 HINFO og EDNS0 OPT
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

  // Koding, dekoding og TCP-rammeinnpakking
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Avgrensing av pakklengd og automatisk setting av TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Grensesnittskildring

### Pakkar og rammar

- `Message::encode`: Kodar eit komplett DNS-pakke og returnerer ein bytearray
- `Message::encode_with_limit`: Kodar opp til ein gjeven bytegrense; ved overskriding ruller han tilbake den aktuelle posten, set `TC` og trunkerer etterfølgjande postar
- `Message::decode`: Verifiserer lengda, tryggleiken til peikarane, grensene for kvar postseksjon og eventuelle etterfølgjande bytear, før han dekodar til ein `Message`
- `encode_tcp_frame`: Legg til ein to-byte stor-endian lengdeprefiks og avviser tomme og for lange pakkar
- `decode_tcp_frame_len`: Les ein to-byte stor-endian lengdeprefiks og avvisar trunkerte prefiks og null lengd
- `hinfo_rfc8482`: Konstruerer ein `HINFO`-post med `CPU` sett til `RFC8482` og tom `OS`-last

### Domenenamn og tekst

- `normalize_name`: Verifiserer lengda på etikettar og heilnamn, fjernar eitt eventuelt punkt på slutten og konverterer til ASCII-småbokstavar; rotdomenet returnerer ei tom streng
- `reverse_owner_key`: Returnerer ASCII-småbokstavbytea av etikettane i omvendt rekkjefølgje, skilde og avslutta med `\0`; rotdomenet returnerer ein tom bytearray
- `encode_txt`: Deler eit byteutsnitt av vilkårleg lengd opp i fleire teckensegment med lengdeprefiks og skriv dei til ein buffer; tomt inndata blir skrive som éin nullbyte
- `decode_txt`: Les samanhengande teckensegment og set dei taplaust saman til ein bytearray

### Konstantar og typar

- Protokollkonstantar: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` og flagga i meldingshovudet `FLAG_*`
- Enumtypar: `QType`, `RCode`, `RData`, `Error`
- Strukturar: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
