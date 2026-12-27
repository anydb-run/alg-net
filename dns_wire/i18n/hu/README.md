# DNS-üzenet-sorformátum kódolása és dekódolása

A `no_std` környezetben használható DNS-üzenet-kódoló és -dekódoló könyvtár, amely az `alloc` könyvtárra támaszkodik, de nem függ a `serde`-től vagy reguláris kifejezésektől. Kezeli az üzenetfejlécet, a kérdési részt, az erőforrás-nyilvántartásokat, a doménnévkompressziót, a túl hosszú szövegek tagolását és a TCP-hossz-előtagos kereteket, dekódoláskor pedig szigorúan korlátozza a kompressziós mutatóugrások számát és irányát.

## Jellemzők

- Teljes támogatás az `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` és az ismeretlen típusú `Raw` rekordokhoz
- A doménnév-kódolás beépített, rögzített veremkapacitású kompressziós táblázatot használ, így nincs szükség halmozott hash-táblázatra; az `SRV` rekordok céldoménjeinél az RFC 2782 előírásai szerint letiltja a kompressziót
- A doménnév-dekódolás szigorúan előrefelé mutató kompressziós mutatókat követel meg, és elutasítja a hátrafelé mutató ugrásokat, önhivatkozásokat, hurokalkotást, túlzott ugrásszámot, túl hosszú címkéket és túl hosszú teljes neveket
- A túl hosszú `TXT` rekordokat automatikusan a karakterenkénti szakaszhossz-korlát szerint tagolja kódoláskor, dekódoláskor pedig veszteségmentesen egyesíti őket, így közvetlenül támogatja az RSA-2048 nyilvános kulcsú rekordokat
- Az `encode_with_limit` túlhaladáskor automatikusan visszavonja a befejezetlen rekordokat, beállítja a `TC` jelzőbitet, és frissíti az egyes szakaszok számlálóit
- Elérhető a `reverse_owner_key` függvény a fordított kisbetűs kulcsokhoz, valamint a `normalize_name` függvény a nevek normalizálásához, ami megkönnyíti a rendezett kulcs-érték tárolást és a helyettesítőjel-előtagokra történő visszalépést
- Elérhető a `hinfo_rfc8482` segédfüggvény a megfelelő konstrukcióhoz, valamint a TCP-hossz-előtagos keretek kódolásához és dekódolásához

## Használat

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Doménnév normalizálása és fordított kulcs létrehozása
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Válaszüzenet-fejléc létrehozása
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Túl hosszú TXT-automatikus tagolás kódoláskor, RFC 8482 szerinti HINFO-val és EDNS0 OPT-tel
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

  // Kódolás, dekódolás és TCP-keretbe foglalás
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Üzenet hosszának korlátozása és a TC jelzőbit automatikus beállítása
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Felületi ismertető

### Üzenetek és keretek

- `Message::encode`: Kódol egy teljes DNS-üzenetet, és visszaadja a bájttömböt
- `Message::encode_with_limit`: A megadott bájtkorlát szerint kódol; túlhaladáskor visszavonja az aktuális rekordot, beállítja a `TC` jelzőbitet, és levágja a további rekordokat
- `Message::decode`: Ellenőrzi a hosszúságot, a mutatók biztonságosságát, az egyes rekordok határait és a végző bájtokat, majd `Message`-ként dekódol
- `encode_tcp_frame`: Két bájtos, nagy végű hossz-előtagot fűz hozzá; elutasítja az üres és a túl hosszú üzeneteket
- `decode_tcp_frame_len`: Olvas egy két bájtos, nagy végű hossz-előtagot; elutasítja a csonkolt előtagokat és a nulla hosszúságot
- `hinfo_rfc8482`: Olyan `HINFO`-rekord-tartalmat hoz létre, amelynek `CPU` értéke `RFC8482`, `OS` értéke pedig üres

### Doménevek és szövegek

- `normalize_name`: Ellenőrzi a címkék és a teljes név hosszát, eltávolít egy esetleges végpontot, majd kisbetűs ASCII-ra alakít; a gyökérdomén esetén üres karakterláncot ad vissza
- `reverse_owner_key`: A címkék fordított sorrendjében adja vissza a kisbetűs ASCII-bájtokat, `\0` karakterrel elválasztva és zárva; a gyökérdomén esetén üres bájttömböt ad vissza
- `encode_txt`: Tetszőleges hosszúságú bájtvágányt több, hossz-előtaggal ellátott karakteres szakaszra bont, és a pufferbe írja; üres bemenet esetén egyetlen nullbájtot ír
- `decode_txt`: Folytonos karakteres szakaszokat olvas, és veszteségmentesen egyesít bájttömbbé

### Konstanták és típusok

- Protokollkonstanták: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` és a fejléc jelzőbitei: `FLAG_*`
- Enumerációs típusok: `QType`, `RCode`, `RData`, `Error`
- Struktúrák: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
