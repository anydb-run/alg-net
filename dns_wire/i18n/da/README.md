# DNS-pakkeformateringskodning og -afkodning

DNS-pakkekodning og -afkodning til `no_std`-miljøer; afhænger af `alloc`, men ikke af `serde` eller regulære udtryk. Dækker meddelelseshoved, spørgsmålssektion, ressourceposter, domænenavnskomprimering, opdeling af lange tekststrenge samt TCP-længdepræfixrammer, og begrænser strengt komprimeringspegerspringenes antal og retning under afkodning.

## Funktioner

- Fuld understøttelse af `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` og den ukendte type `Raw`
- Domænenavnskodningen bruger en indbygget komprimeringstabel med fast stakkapacitet uden hash-tabel på heapen; komprimering af måldomæner i `SRV`-poster deaktiveres i overensstemmelse med RFC 2782
- Domænenavnsafkodning kræver, at komprimeringspegerespring udelukkende peger fremad; forlængespring, selvreferencer, løkker, overskridelse af springgrænsen, for lange etiketter og for lange fulde navne afvises
- For lange `TXT`-poster opdeles automatisk efter tegensegmentgrænsen under kodning og samles tabfrit under afkodning, hvilket direkte understøtter poster med RSA-2048-publikumnøgler
- `encode_with_limit` ruller ufuldstændige poster tilbage ved overskridelse af grænsen, sætter `TC`-flaget og opdaterer segmenttællingerne
- Tilbyder `reverse_owner_key` (omvendt småskrevet nøgle) og `normalize_name` (normalisering) for let sorteret nøgle-værdi-lagring og wildcard-præfiks-tilbagefald
- Tilbyder `hinfo_rfc8482` til hjælpkonstruktion samt kodning og afkodning af TCP-længdepræfixrammer

## Brug

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Domænenavnsnormalisering og generering af omvendt nøgle
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Konstruktion af meddelelseshoved til svar
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Automatisk opdeling og kodning af lange TXT-poster, med RFC 8482 HINFO og EDNS0 OPT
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

  // Kodning, afkodning og indpakning i TCP-rammer
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Begrænsning af pakkelængde og automatisk sætning af TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Grænsefladebeskrivelse

### Pakker og rammer

- `Message::encode`: Koder en komplet DNS-meddelelse og returnerer en bytearray
- `Message::encode_with_limit`: Koder meddelelsen inden for en bytegrænse; ved overskridelse rulles den aktuelle post tilbage, `TC` sættes, og efterfølgende poster trunkeres
- `Message::decode`: Validerer længde, pegersikkerhed, postgrænser og efterfølgende bytes, og afkoder derefter til en `Message`
- `encode_tcp_frame`: Føjer et to-byte big-endian-længdepræfix og afviser tomme eller for lange meddelelser
- `decode_tcp_frame_len`: Læser et to-byte big-endian-længdepræfix og afviser trunkerede præfikser og nul-læng
- `hinfo_rfc8482`: Konstruer en `HINFO`-record payload med `CPU` som `RFC8482` og `OS` som tom

### Domænenavne og tekst

- `normalize_name`: Validerer længden på labels og det fulde navn, fjerner et enkelt endepunkt og konverterer til ASCII-småbogstaver; rod-domænet returneres som en tom streng
- `reverse_owner_key`: Udskriver ASCII-småbogstavsbytes i omvendt labelrækkefølge, adskilt og afsluttet med `\0`; rod-domænet returneres som et tomt byte-array
- `encode_txt`: Opdel et byte-slice af vilkårlig længde i flere segmenter med længdepræfixtegn og skriv dem til bufferen; tom indgang skriver ét enkelt nulbyte
- `decode_txt`: Læs sammenhængende tegnsegmenter og sammensæt dem tabfrit til et byte-array

### Konstanter og typer

- Protokolkonstanter: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` samt flagbitene i meddelelseshovedet `FLAG_*`
- Enum-typer: `QType`, `RCode`, `RData`, `Error`
- Strukturer: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
