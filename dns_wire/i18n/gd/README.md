# Codach is dhìocodach foirm-lìn phacaid DNS

Leabharlann chodach is dhìocodach pacaid DNS airson àrainn `no_std`, a' cleachdadh `alloc`, gun `serde` no slat-làimh. A' còmhdach ceann-phacaid, earrann cheist, clàran goireis, crùbadh ainm àite, roinneadh teacsa fada is frèamaichean roimhe-fhaid TCP, agus a' cur crìochan teann air àireamh is stiùir saigheadan crùbachaidh san ìre dhìocodach.

## Feartan

- Taic iomlan airson `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` agus an seòrach mì-aithnichte `Raw`
- Cruth-taibhlidh crùbachaidh le mòdach stacan stèidhichte a-staigh, gun theabhairt-hash air an t-sluabh, agus crùbadh air a chur dheth airson ainmean àite targaid `SRV` a rèir RFC 2782
- Saigheadan crùbachaidh a' ghrùpadh air adhart a-mhàin aig àm dhìocodach, a' dhiùltadh leum air ais, iomraidhean dhiubh fhèin, cearcallan, leum thar crìoch, tag fada is ainm slàn fada
- `TXT` fada air a roinn fèin-ghluaiseach a rèir crìoch nan earrannan caractar, ceangailte gun chall aig àm dhìocodach, a' taic gu dìreach ri clàran earrannag puiblikeach RSA-2048
- Nuair a tha crìoch air a thrèigsinn ann an `encode_with_limit`, thèid an clàr neo-choirceallte a thilleadh fèin-ghluaiseach, bratach `TC` air a shuidheachadh is cunntasan gach earrann air an ath-nuadhachadh
- A' toirt `reverse_owner_key` eanchair ìosal-staig air ais is `normalize_name` gnìomh-normachaidh, airson stòradh eanchair-luach òrdachail is tilleadh air adhart le fo-thosgaire
- A' toirt `hinfo_rfc8482` mar chuideachd a thogail is codach/dhìocodach frèama roimhe-fhaid TCP

## Cleachdadh

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normachadh ainm àite is cruthadh eanchair air ais
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // A' togail ceann-phacaid freagairt
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Codach roinneadh fèin-ghluaiseach TXT fada, le HINFO RFC 8482 agus OPT EDNS0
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

  // Codach/dhìocodach is lìonadh frèama TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Fad a' phacaid air a chuingealachadh agus bratach TC air a shuidheachadh gu fèin-ghluaiseach
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Mìneachadh eadar-aghaidh

### Pacaid is frèamaichean

- `Message::encode`: a' codach pacaid DNS slàn agus a' toradh sreath bhist
- `Message::encode_with_limit`: a' codach a rèir crìoch bhista, nuair a tha an crìoch air a thrèigsinn thèid an clàr làithreach a thilleadh, `TC` air a shuidheachadh is clàran air adhart air an gearradh
- `Message::decode`: a' dearbhadh fad, tèarainteachd saigheadan, crìochan clàran gach earrann is bhistean crìochnach, an uair sin a' dhìocodach gu `Message`
- `encode_tcp_frame`: a' cur roimhe-fhaid dà bhist ann an òrd mhòr, a' dhiùltadh pacaid falamh is pacaid ro fhada
- `decode_tcp_frame_len`: a' leughadh roimhe-fhaid dà bhist ann an òrd mhòr, a' dhiùltadh roimhe gearraichte is fad neoni
- `hinfo_rfc8482`: a' togail cìs-chlàr `HINFO` le `CPU` mar `RFC8482` is `OS` falamh

### Ainmean àite is teacsa

- `normalize_name`: a' dearbhadh fad tag is ainm slàn, a' toir air falbh puing deireannach singilte is a' tionndadh gu ìosal-staig ASCII, a' toradh sreath falamh airson an tùis àite
- `reverse_owner_key`: a' toadh bhistean ìosal-staig ASCII ann an òrd air ais a rèir tag, air an sgaradh is air an crìochnachadh le `\0`, a' toradh sreath bhista falamh airson an tùis àite
- `encode_txt`: a' roinneadh gearradh bhista de fhad sam bith gu earrannan caractar le roimhe-fhaid, air an sgrìobhadh san bhuafair, bhist neoni singilte air a sgrìobhadh airson ionnadh falamh
- `decode_txt`: a' leughadh earrannan caractar leantainneach is ceangal aca gun chall gu sreath bhist

### Cunbhaltan is seòrsaichean

- Cunbhaltan pròtocal: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` is brataichean cheann-phacaid `FLAG_*`
- Seòrsaichean enum: `QType`, `RCode`, `RData`, `Error`
- Structaran: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
