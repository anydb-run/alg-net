# Kódování a dekódování lineárního formátu DNS zpráv

Knihovna pro kódování a dekódování DNS zpráv v prostředí `no_std`, závisí na `alloc`, nikoli na `serde` ani regulárních výrazech. Zahrnuje hlavičku zprávy, sekci otázek, záznamy zdrojů, kompresi doménových jmen, segmentaci překročeného textu i rámce s prefixem délky TCP a při dekódování přísně omezuje počet i směr skoků kompresních ukazatelů.

## Funkcionality

- Plná podpora typů `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` a neznámého typu `Raw`
- Kódování doménových jmen používá vestavěnou kompresní tabulku s pevnou kapacitou zásobníku, bez hashovací tabulky na haldě, a podle RFC 2782 zakazuje kompresi cílových doménových jmen v záznamech `SRV`
- Dekódování doménových jmen vynucuje, aby kompresní ukazatele přísně směřovaly dopředu; odmítá skoky dozadu, samoreferenci, cykly, překročení limitu skoků, příliš dlouhé značky i příliš dlouhá úplná jména
- Příliš dlouhé záznamy `TXT` se při kódování automaticky rozdělí podle maximální délky segmentu znaků a při dekódování se bez ztrát spojí, což přímo podporuje záznamy s veřejnými klíči RSA-2048
- `encode_with_limit` při překročení limitu automaticky vrátí neúplný záznam, nastaví příznak `TC` a aktualizuje počty jednotlivých segmentů
- Poskytuje funkci `reverse_owner_key` pro reverzní klíče v malých písmenech a `normalize_name` pro normalizaci jmen, což usnadňuje uspořádané ukládání klíčových hodnot i zpětné vyhledávání s předponami zástupných znaků
- Poskytuje pomocnou funkci `hinfo_rfc8482` pro konstrukci záznamu i kódování a dekódování rámců s prefixem délky TCP

## Použití

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalizace doménových jmen a generování reverzních klíčů
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Konstrukce hlavičky odpovědní zprávy
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Automatické segmentované kódování dlouhých záznamů TXT, včetně HINFO podle RFC 8482 a EDNS0 OPT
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

  // Kódování, dekódování a zabalení do TCP rámců
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Omezení délky zprávy a automatické nastavení příznaku TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Popis rozhraní

### Zprávy a rámce

- `Message::encode`: Zakóduje kompletní DNS zprávu a vrátí pole bajtů
- `Message::encode_with_limit`: Zakóduje zprávu podle horní hranice počtu bajtů; při překročení limitu vrátí aktuální záznam, nastaví příznak `TC` a ořízne následující záznamy
- `Message::decode`: Po ověření délky, bezpečnosti ukazatelů, hranic jednotlivých záznamů a případných navazujících bajtů dekóduje zprávu na `Message`
- `encode_tcp_frame`: Přidá dvoubajtový prefix délky ve velkém-endiánu a odmítne prázdné i příliš dlouhé zprávy
- `decode_tcp_frame_len`: Přečte dvoubajtový prefix délky ve velkém-endiánu a odmítne oříznutý prefix i nulovou délku
- `hinfo_rfc8482`: Vytvoří náplň záznamu `HINFO` s `CPU` nastaveným na `RFC8482` a prázdným `OS`

### Doménová jména a text

- `normalize_name`: Ověří délku značek i úplného jména, odstraní jediný koncový tečku a převede vše na malá písmena ASCII; pro kořenovou doménu vrátí prázdný řetězec
- `reverse_owner_key`: Vytiskne bajty malých písmen ASCII v obráceném pořadí značek, oddělené a zakončené znakem `\0`; pro kořenovou doménu vrátí prázdné pole bajtů
- `encode_txt`: Rozdělí byte slice libovolné délky na více segmentů znaků s prefixem délky a zapíše je do bufferu; prázdný vstup zapíše jako jediný nulový bajt
- `decode_txt`: Přečte po sobě jdoucí segmenty znaků a bez ztrát je spojí do pole bajtů

### Konstanty a typy

- Konstanty protokolu: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` a příznaky hlavičky zprávy `FLAG_*`
- Enumové typy: `QType`, `RCode`, `RData`, `Error`
- Struktury: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
