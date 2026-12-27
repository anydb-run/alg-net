# DNS mezuen lerro-formatuaren kodetzea eta deskodetzea

`no_std` inguruneetarako DNS mezuen kodetze- eta deskodetze-liburutegia; `alloc`-en mende dago, baina ez `serde`-ren edo adierazpen erregularren mende. Mezu-buruak, galdera-atalak, baliabide-erregistroak, domeinu-konpresioa, testu oso luzeen zatiketa eta TCP luzera-prefixoko fotogramak hartzen ditu barne; deskodetze-fasean, gainera, konpresio-adierazlearen jauzi-kopurua eta norabidea zorrotz mugatzen ditu.

## Ezaugarriak

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` eta `Raw` mota ezezaguna osorik babesten ditu
- Domeinu-kodetzeko integratutako konpresio-taula dauka, esteka finkoko stack batean, heap-eko hashtaularik behar gabe; gainera, RFC 2782ren arabera, `SRV`-ren helburu-domeinuen konpresioa desgaitzen du
- Domeinu-deskodetzeak konpresio-adierazleak zorrotz aurrerantz erreferentzia egitera behartzen ditu; atzerako jauziak, autoerreferentziak, zikloak, jauzi-kopuru gehiegizkoak, etiketa gehiegizko luzeak eta izen oso gehiegizko luzeak baztertzen ditu
- `TXT` oso luzeak automatikoki zatitzen ditu karaktere-atalen gehieneko luzeraren arabera kodetzean, eta deskodetzean galerarik gabe elkartzen ditu; zuzenean babesten ditu RSA-2048 giltza publikoko erregistroak
- `encode_with_limit` funtzioak, muga gainditzean, erregistro osatu gabeak automatikoki atzera egiten ditu, `TC` bandera jartzen du eta atal bakoitzaren zenbaketa eguneratzen du
- `reverse_owner_key` funtzioa eskaintzen du, txiki-letan eta alderantziz ordenatutako giltzak sortzeko, eta `normalize_name` funtzioa, izenak normalizatzeko; biak giltza-balioen biltegiratze ordenatuaren eta wild card prefijoen atzera-egitearen errazteko dira
- `hinfo_rfc8482` laguntza-funtzioa eskaintzen du, eta TCP luzera-prefixoko fotgramen kodetzea eta deskodetzea ere bai

## Erabilera

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Domeinua normalizatu eta alderantzizko giltza sortu
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Erantzun-mezuaren burua eraiki
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // TXT oso luzea automatikoki zatitu eta kodetu, RFC 8482 HINFO eta EDNS0 OPT erantsita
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

  // Kodetu, deskodetu eta TCP fotograma batean bildu
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Mugatu mezuaren luzera eta automatikoki ezarri TC bandera
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Interfazeen deskribapena

### Mezuak eta fotogramak

- `Message::encode`: DNS mezu osoa kodetu eta byte-array bat itzultzen du
- `Message::encode_with_limit`: byte-muga batekin kodetzen du; muga gainditzean, uneko erregistroa atzera egiten du, `TC` bandera jartzen du eta ondorengo erregistroak mozten ditu
- `Message::decode`: luzera, adierazle-segurtasuna, erregistro-atalen mugak eta amaierako byteak egiaztatu ondoren, `Message` batean deskodetzen du
- `encode_tcp_frame`: bi byteko big-endian luzera-prefixoa erantsi egiten du, eta mezu hutsak nahiz mezu gehiegizko luzeak baztertzen ditu
- `decode_tcp_frame_len`: bi byteko big-endian luzera-prefixoa irakurri egiten du, eta prefixu moztuak nahiz zero luzerakoak baztertzen ditu
- `hinfo_rfc8482`: `CPU` balioa `RFC8482` eta `OS` balioa hutsik duen `HINFO` erregistroaren karga erabilgarria sortzen du

### Domeinuak eta testua

- `normalize_name`: etiketen eta izen osoaren luzerak egiaztatu egiten ditu, amaierako puntu bakarra kendu eta ASCII txikira bihurtzen du; erro-domeinua izanik gero, kadena hutsa itzultzen du
- `reverse_owner_key`: etiketak alderantziz ordenatutako ASCII karaktere txikien byte gisa ematen ditu, `\0` karakterearekin bereizita eta amaieran; erro-domeinua izanik gero, byte-array hutsa itzultzen du
- `encode_txt`: edozein luzerako byte-slice bat luzera-prefixodun karaktere-atal anitzetan zatitu eta buferrean idazten du; sarrera hutsa izanik gero, zero-byte bakarra idazten du
- `decode_txt`: jarraikako karaktere-atalak irakurri eta galerarik gabe elkartu egiten ditu byte-array batean

### Konstanteak eta motak

- Protokoloaren konstanteak: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` eta mezu-buruko `FLAG_*` banderak
- Enumerazio motak: `QType`, `RCode`, `RData` eta `Error`
- Egiturak: `Header`, `Question`, `ResourceRecord`, `EdnsOpt` eta `Message`
