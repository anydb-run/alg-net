# DNS-pakettien rivimuodon koodaus ja dekoodaus

DNS-pakettien koodaus- ja dekoodauskirjasto `no_std`-ympäristöön. Riippuu `alloc`-kirjastosta, mutta ei `serde`-kirjastosta eikä säännöllisistä lausekkeista. Käsittelee viestin otsikon, kysymysosan, resurssitietueet, verkkotunnusten pakkaamisen, erittäin pitkien tekstien jakamisen osiin sekä TCP-pituusalkuiset puitteet. Dekoodauksen aikana pakkauspisteiden hyppyjen lukumäärää ja suuntaa rajoitetaan tiukasti.

## Ominaisuudet

- Täysi tuki tyypeille `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` sekä tuntemattomille tyypeille `Raw`
- Verkkotunnusten koodauksessa käytetään sisäänrakennettua kiinteän pino-kapasiteetin pakkaustaulukkoa ilman dynaamista hashtaulukkoa. `SRV`-tietueiden kohdeverkkotunnusten pakkaaminen kielletään RFC 2782:n mukaisesti
- Verkkotunnusten dekoodauksessa pakkauspisteiden on viitattava tiukasti taaksepäin aiempaan sijoitukseen. Etenevät hypyt, itserefereenssit, silmukat, hyppyjen lukumäärän ylitys, liian pitkät tunnukset ja liian pitkät kokonaisnimet hylätään
- Erittäin pitkät `TXT`-tietueet jaetaan automaattisesti merkkiosien enimmäispituuden mukaan koodauksessa. Dekoodauksessa ne liitetään vahingoittumatta takaisin, mikä tukee suoraan esimerkiksi RSA-2048-julkaisemien avainten kaltaisia tietueita
- `encode_with_limit` palauttaa automaattisesti kokoonnemen tietueen ennalleen rajan ylittyessä, asettaa `TC`-lipun ja päivittää osien lukumäärät
- Tarjoaa `reverse_owner_key`-käänteisen pienkirjainavaimen ja `normalize_name`-normalointifunktion järjestettyä avain–arvo-tallennusta ja jokeri-etuliitteen takaisinvetoa varten
- Tarjoaa `hinfo_rfc8482`-rakennustuen ja TCP-pituus-etuliitteisen kehyksen koodauksen ja purkutyksen

## Käyttö

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Verkkotunnusen normalointi ja käänteisen avaimen generointi
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Vastausviestin otsikon rakentaminen
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Liian pitkän TXT-tietueen automaattinen paloiteltu koodaus, mukana RFC 8482 HINFO ja EDNS0 OPT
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

  // Koodaus, purku ja TCP-kehyksen kapselointi
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Viestin pituuden rajoittaminen ja TC-bitin automaattinen asetus
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Rajapintakuvaus

### Viestit ja kehykset

- `Message::encode`: Koodaa koko DNS-viestin ja palauttaa tavutaulukon
- `Message::encode_with_limit`: Koodaa tavurajan mukaisesti; rajan ylittyessä palauttaa nykyisen lokituksen, asettaa `TC`:n ja katkaisee seuraavat lokitukset
- `Message::decode`: Dekoodaa `Message`:ksi tarkistaen pituuden, osoittimen turvallisuuden, lokitusrakenteiden rajat ja jäljittävät tavut
- `encode_tcp_frame`: Lisää kaksitavuisen big-endian-pituus-etuliitteen ja hylkää tyhjät sekä liian pitkät viestit
- `decode_tcp_frame_len`: Luku kaksitavuisen big-endian-pituus-etuliitteen ja hylkää katkaistut etuliitteet sekä nollapituudet
- `hinfo_rfc8482`: Rakentaa `HINFO`-lokituksen kuorman, jossa `CPU` on `RFC8482` ja `OS` tyhjä

### Verkkotunnukset ja teksti

- `normalize_name`: Tarkistaa etiketin ja täyden nimen pituuden, poistaa yhden loppupisteen ja muuttaa ASCII-pienkirjaimiin; juuridomeeni palauttaa tyhjän merkkijonon
- `reverse_owner_key`: Tulostaa etiketit käänteisessä järjestyksessä ASCII-pienkirjaimina `\0`-erottimilla ja loppumerkkinä; juuridomeeni palauttaa tyhjän tavutaulukon
- `encode_txt`: Jaka mielivaltaisen mittaisen tavujono pituus-etuliitteisiin osiin ja kirjoittaa ne puskuuriin; tyhjälle syötteelle kirjoittaa yhden nollatavun
- `decode_txt`: Luku peräkkäisiä merkkijono-osuja ja liittää ne menettämättömästi tavutaulukoksi

### Vakiot ja tyypit

- Protokolliavakiot: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` sekä viestiotsikon liput `FLAG_*`
- Luetellut tyypit: `QType`, `RCode`, `RData`, `Error`
- Struktuurit: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
