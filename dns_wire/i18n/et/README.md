# DNS-pakettide bittitasandi vormingu kodeerimine ja dekodeerimine

`no_std`-keskkonna DNS-pakettide kodeerimis- ja dekodeerimisraamatukogu, mis sõltub `alloc`-ist, kuid mitte `serde`-st ega regulaaravaldistest. Toetab pealkirja, küsimusosa, ressursirekordit, domeeninime kompressiooni, ülipikkade tekstide fragmenteerimist ning TCP pikkuseprefiksidega raame; dekodeerimise käigus piiratakse rangelt kompressiooniviitete hüpete arvu ja suunda.

## Omadused

- Tüüpide `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` ning tundmatute tüüpide `Raw` täielik tugi
- Domeeninime kodeerimisel on sisseehitatud fikseeritud mahutavusega kompressioonitabel, mis ei vaja heapis olevat hästitabelit; lisaks keelatakse RFC 2782 kohaselt `SRV` sihtdomeenide kompressioon
- Domeeninime dekodeerimisel nõutakse, et kompressiooniviited viitaksid rangelt ettepoole; tagasisuunalised viited, endaviiited, tsüklid, liiga palju hüppeid, ülipikad märgid ja ülipikad kogu nimed lükatakse tagasi
- Ülipikad `TXT`-väärtused kodeeritakse automaatselt tähtede maksimaalse lubatud pikkuse järgi fragmentideks ning dekodeerimisel ühendatakse need kahjustamata, toetades otse RSA-2048 avaliku võtmega rekordeid
- `encode_with_limit` tagandab automaatselt poolelioleva rekordi, kui pikkusepiirang ületatakse, seab `TC`-märgi ja uuendab iga fragmendi arvestust
- Pakutakse `reverse_owner_key`-i, mis genereerib tagurpidi väiketahega võtme, ning `normalize_name`-i, mis normaliseerib nime; need hõlbustavad järjestatud võti-väärtuse salvestamist ja viimendusprefiksidele tagasipöördumist
- Pakutakse `hinfo_rfc8482`-i `HINFO`-rekordi koostamiseks ning TCP pikkuseprefiksidega raamide kodeerimiseks ja dekodeerimiseks

## Kasutamine

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Domeeninime normaliseerimine ja tagurpidi võtme genereerimine
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Vastuse pealkirja koostamine
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Ülipika TXT automaatne fragmenteerimine ja kodeerimine koos RFC 8482 HINFO-ga ning EDNS0 OPT-iga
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

  // Kodeerimine, dekodeerimine ja TCP-raamidesse pakendamine
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Paketi pikkuse piiramine ja TC-märgi automaatne seadistamine
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Liidese kirjeldus

### Paketid ja raamid

- `Message::encode`: kodeerib tervikliku DNS-paketi ja tagastab baitide massiivi
- `Message::encode_with_limit`: kodeerib paketi määratud baitide suuruse piiranguni; piirangu ületamisel tagandab poolelioleva rekordi, seab `TC`-märgi ja lõikab järgnevad rekordid ära
- `Message::decode`: kontrollib pikkust, viitete ohutust, iga fragmendi rekordipiire ning järelbaidid ja dekodeerib andmed `Message`-iks
- `encode_tcp_frame`: lisab kaks baiti suuruse big-endian pikkuseprefiksi ning lükkab tühjad või liiga pikad paketid tagasi
- `decode_tcp_frame_len`: loeb kaks baiti suuruse big-endian pikkuseprefiksi ning lükkab poolelioleva prefiksi või nullpikkuse tagasi
- `hinfo_rfc8482`: koostab `HINFO`-rekordi kasuliku koorma, mille `CPU` on `RFC8482` ja `OS` on tühi

### Domeeninimed ja tekst

- `normalize_name`: kontrollib märgi ja kogu nime pikkust, eemaldab ühe viimase punkti ning teisendab ASCII väiketahega; juurdomeenilt tagastatakse tühi string
- `reverse_owner_key`: väljastab märgid tagurpidi ASCII väiketahega, eraldatuna `\0`-ga ja lõpetatuna sellega; juurdomeenilt tagastatakse tühi baitide massiiv
- `encode_txt`: jagab mis tahes pikkusega baitide lõigu mitmeks pikkuseprefiksega tähtefragmentiks ja kirjutab need puhvrisse; tühise sisendi korral kirjutatakse üks nullbait
- `decode_txt`: loeb järjestikuseid tähtefragmente ja ühendab need kahjustamata baitide massiiviks

### Konstandid ja tüübid

- Protokolli konstandid: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` ning pealkirja märgid `FLAG_*`
- Loenditüübid: `QType`, `RCode`, `RData`, `Error`
- Struktuurid: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
