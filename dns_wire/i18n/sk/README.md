# Kódovanie a dekódovanie lineárneho formátu DNS správ

Knižnica na kódovanie a dekódovanie DNS správ pre prostredie `no_std`, závisí na `alloc`, nezávisí na `serde` ani regulárnych výrazoch. Pokrýva hlavičku správy, sekciu otázok, záznamy o zdrojoch, kompresiu doménových mien, segmentáciu nadmerného textu aj rámce s predponou dĺžky TCP a pri dekódovaní prísne obmedzuje počet aj smer preskokov kompresných ukazovateľov.

## Funkcionality

- Úplná podpora typov `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` a neznámeho typu `Raw`
- Kódovanie doménových mien využíva vstavanú kompresnú tabuľku s pevnou kapacitou zásobníka, bez potreby hashovacej tabuľky v haldé; podľa RFC 2782 zakazuje kompresiu cieľových doménových mien v záznamoch `SRV`
- Dekódovanie doménových mien vyžaduje, aby kompresné ukazovatele smerovali výlučne dopredu; odmieta preskok dozadu, samoreferenciu, cyklus, prekročenie maximálneho počtu preskokov, nadmernú dĺžku značky aj nadmernú dĺžku úplného mena
- Nadmerné záznamy `TXT` sa pri kódovaní automaticky rozdelia podľa maximálnej dĺžky segmentu znakov a pri dekódovaní sa bez straty údajov spojia, čím priamo podporujú záznamy s verejným kľúčom RSA-2048
- `encode_with_limit` pri prekročení limitu automaticky zruší neúplný záznam, nastaví príznak `TC` a aktualizuje počty jednotlivých segmentov
- Ponúka `reverse_owner_key` na vytvorenie reverzného kľúča v malých písmenách a `normalize_name` na normalizáciu mien, čo uľahčuje usporiadané ukladanie kľúčov a hodnôt aj spätné prechádzanie na zástupné predpony
- Ponúka `hinfo_rfc8482` na pomocnú tvorbu záznamu a kódovanie/dekódovanie rámcov s predponou dĺžky TCP

## Použitie

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalizácia doménových mien a vytvorenie reverzných kľúčov
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Tvorba hlavičky odpovede
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Automatické segmentované kódovanie nadmerného TXT spolu s HINFO podľa RFC 8482 a EDNS0 OPT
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

  // Kódovanie, dekódovanie a zabalenie do TCP rámcov
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Obmedzenie dĺžky správy a automatické nastavenie príznaku TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Popis rozhrania

### Správy a rámce

- `Message::encode`: zakóduje celú DNS správu a vráti pole bajtov
- `Message::encode_with_limit`: zakóduje správu podľa maximálnej dĺžky v bajtoch; pri prekročení limitu zruší aktuálny záznam, nastaví príznak `TC` a oseká nasledujúce záznamy
- `Message::decode`: po overení dĺžky, bezpečnosti ukazovateľov, hraníc jednotlivých záznamov aj prítomnosti dodatočných bajtov dekoduje správu na `Message`
- `encode_tcp_frame`: pridá dvojbajtovú veľkoendianovú predponu dĺžky a odmietne prázdne alebo príliš dlhé správy
- `decode_tcp_frame_len`: prečíta dvojbajtovú veľkoendianovú predponu dĺžky a odmietne orezanú predponu či nulovú dĺžku
- `hinfo_rfc8482`: vytvorí náplň záznamu `HINFO` s `CPU` nastaveným na `RFC8482` a prázdne `OS`

### Doménové mená a text

- `normalize_name`: overí dĺžky značiek aj úplného mena, odstráni jediný koncový bod a prevedie meno na ASCII malé písmená; koreňovú doménu vráti ako prázdny reťazec
- `reverse_owner_key`: vypíše ASCII malé písmená značiek v obrátenom poradí, oddelené a zakončené znakom `\0`; koreňovú doménu vráti ako prázdne pole bajtov
- `encode_txt`: rozdelí ľubovoľné pole bajtov na viaceré segmenty znakov s predponou dĺžky a zapíše ich do vyrovnávacej pamäte; prázdny vstup zapíše ako jeden nulový bajt
- `decode_txt`: prečíta po sebe nasledujúce segmenty znakov a bez straty údajov ich spojí do poľa bajtov

### Konštanty a typy

- Konštanty protokolu: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` a príznaky hlavičky správy `FLAG_*`
- Typy enumerácií: `QType`, `RCode`, `RData`, `Error`
- Štruktúry: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
