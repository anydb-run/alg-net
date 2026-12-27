# Kodning och avkodning av DNS-pakets linjeformat

Bibliotek för kodning och avkodning av DNS-paket i en `no_std`-miljö, med beroende av `alloc` men inte av `serde` eller reguljära uttryck. Täcker meddelandeheader, frågeavsnitt, resursposter, domännamnskompresion, uppdelning av för långa texter samt TCP-längdprefixramar, och begränsar strikt antalet hopp och riktning för kompressionspekare under avkodning.

## Funktioner

- Fullt stöd för `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` samt okänd typ `Raw`
- Domännamnskodningen har en inbyggd kompressionstabell med fast stackkapacitet, utan behov av heap-baserad hashtabell, och inaktiverar kompression för `SRV`-mål domännamn enligt RFC 2782
- Domännamnsavkodningen kräver att kompressionspekare strikt pekar framåt, och nekar bakåthopp, självreferenser, loopar, för många hopp, för långa etiketter samt för långa fullständiga namn
- För långa `TXT`-poster delas automatiskt upp i segment enligt teckenlängdsgränsen vid kodning, och fogas förlustfritt samman vid avkodning, vilket direkt stödjer poster av typen RSA-2048 publikeykel
- `encode_with_limit` rullar automatiskt tillbaka ofullständiga poster vid överskriden gräns, sätter `TC`-flaggan och uppdaterar räkningen för varje segment
- Tillhandahåller `reverse_owner_key` för omvända, gemena nycklar samt `normalize_name` för normalisering, vilket underlättar sorterad nyckel-värde-lagring och tillbakagång med jokerteckenprefix
- Tillhandahåller `hinfo_rfc8482` för enkel konstruktion samt kodning och avkodning av TCP-längdprefixramar

## Användning

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalisering av domännamn och generering av omvända nycklar
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Konstruera svar-meddelandeheader
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Automatisk segmentering och kodning av för långa TXT-poster, med RFC 8482 HINFO och EDNS0 OPT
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

  // Kodning, avkodning och inkapsling i TCP-ramar
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Begränsa paketlängd och sätt automatiskt TC-flaggan
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Gränssnittsbeskrivning

### Paket och ramar

- `Message::encode`: Kodar ett komplett DNS-paket och returnerar en bytearray
- `Message::encode_with_limit`: Kodar enligt bytegräns; vid överskriden gräns rullas den aktuella posten tillbaka, `TC`-flaggan sätts och efterföljande poster trunkeras
- `Message::decode`: Validerar längd, pekarsäkerhet, gränser för varje postsegment samt efterföljande bytes, och avkodar sedan till en `Message`
- `encode_tcp_frame`: Lägger till ett tvåbytes stort-endian-längdprefix och nekar tomma eller för långa paket
- `decode_tcp_frame_len`: Läser ett tvåbytes stort-endian-längdprefix och nekar trunkerade prefix eller nollängd
- `hinfo_rfc8482`: Konstruerar en `HINFO`-postlast med `CPU` som `RFC8482` och tom `OS`

### Domännamn och text

- `normalize_name`: Validerar etikett- och fullständigt namnlängd, tar bort en eventuell avslutande punkt och konverterar till ASCII-gemena; rot-domänen returneras som en tom sträng
- `reverse_owner_key`: Returnerar etiketterna i omvänd ordning som ASCII-gemena bytes, separerade och avslutade med `\0`; rot-domänen returneras som en tom bytearray
- `encode_txt`: Delar upp en byte-slice av valfri längd i flera teckensegment med längdprefix och skriver dem till en buffert; tom indata skriver ett enda nollbyte
- `decode_txt`: Läser sammanhängande teckensegment och fogar dem förlustfritt till en bytearray

### Konstanter och typer

- Protokollkonstanter: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` samt meddelandeheader-flaggor `FLAG_*`
- Enumeratetyper: `QType`, `RCode`, `RData`, `Error`
- Strukturer: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
