# Kodado kaj malkodado de la drata formato de DNS-mesaĝoj

Biblioteko por kodado kaj malkodado de DNS-mesaĝoj en `no_std`-mezo, dependanta de `alloc`, sed ne de `serde` aŭ regulaj esprimoj. Ĝi kovras la ĉefkapon, la demandosekcion, rimedregistrojn, domajnan kunpremadon, segmentadon de tro longaj tekstoj kaj kadrojn kun TCP-longa prefikso, kaj dum la malkoda etapo strikte limigas la nombron kaj direkton de saltojn de kunpremadaj indikiloj.

## Trajtoj

- Kompleta subteno de `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` kaj la nekonata tipo `Raw`
- Domajna kodado enhavas enkonstruan fikskapacitan stekan kompresotabelon, sen bezono de haŝtabelo en la ĝetstako, kaj laŭ RFC 2782 malvalidigas kompresiĝon por `SRV` cel-domajnoj
- Domajna dekodado postulas ke kompresaj indikiloj strikte referu al antaŭaj pozicioj, rifuzante antaŭajn saltojn, memreferencojn, ciklojn, trograndajn salt-nombrojn, trolongajn etikedojn kaj trolongajn plenajn nomojn
- Trolongaj `TXT` aŭtomate dividatas laŭ karaktersegmenta maksimumo por kodado, dekodante senperde kunigante, rekte subtenante publikŝlosilajn registrojn de tipo RSA-2048
- `encode_with_limit` ĉe limtransiro aŭtomate revenigas neplenigitajn registrojn, starigas la `TC`-flagon kaj ĝisdatigas la sekciumerojn
- Provizas `reverse_owner_key` invers-ordan minuskularan ŝlosilon kaj `normalize_name` normaligan funkcion, por faciligi ordatan ŝlosil-valoran stokadon kaj ŝablonan prefikan rezerton
- Provizas `hinfo_rfc8482` helpkonstruon kaj kodadon/dekodadon de TCP longoprefiksaj kadroj

## Uzado

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Domajna normaligo kaj invers-orda ŝlosilgenero
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Konstrui respondan mesaĝan kapon
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Trolongaj TXT aŭtomate segmente kodataj, kun RFC 8482 HINFO kaj EDNS0 OPT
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

  // Kodado kaj dekodado kun TCP-kadra enkapsulado
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Limigi mesaĝan longon kaj aŭtomate starigi TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Interfaca priskribo

### Mesaĝoj kaj kadroj

- `Message::encode`: Kodi plenan DNS-mesaĝon kaj revenigi bajaran aron
- `Message::encode_with_limit`: Kodi laŭ bajara maksimumo, ĉe limtransiro revenigi aktualan registrion, starigi `TC` kaj trankonadi sekvajn registrojn
- `Message::decode`: Post validigo de longo, indikila sekureco, sekciumaj registrolimoj kaj sekvantaj bajaroj, dekodi al `Message`
- `encode_tcp_frame`: Alĵeti du-bajan grandordan longoprefigson, rifuzante malplenajn mesaĝojn kaj trolongajn mesaĝojn
- `decode_tcp_frame_len`: Legi du-bajan grandordan longoprefigson, rifuzante tranĉitajn prefiksojn kaj nulan longon
- `hinfo_rfc8482`: Konstrui `HINFO` registran ŝarĝon, kie `CPU` estas `RFC8482` kaj `OS` estas nula

### Domajnoj kaj teksto

- `normalize_name`: Validigi etikedajn kaj plenajn nomajn longojn, forigi ununulan finaĵpunkton kaj konverti al ASCII minuskulo; radikdomajno revenigas videson
- `reverse_owner_key`: Eldoni laŭ etikedojn en inversa ordo kiel ASCII minuskulajn bajarojn, dividitajn kaj finitajn per `\0`; radikdomajno revenigas malplenan bajaran aron
- `encode_txt`: Dividi ajnan longan bajaran tringon en plurajn longoprefiksajn karaktersementojn kaj skribi en bufedon; malplena enigo skribas ununulan nul-bajaron
- `decode_txt`: Legi konsevajn karaktersementojn kaj senperde kunigi en bajaran aron

### Konstantoj kaj tipoj

- Protocolaj konstantoj: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` kaj mesaĝ-kapaj flagoj `FLAG_*`
- Enumeraĵaj tipoj: `QType`, `RCode`, `RData`, `Error`
- Strukturoj: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
