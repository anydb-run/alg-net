# Kodiranje in dekodiranje žičnega formata DNS-sporočil

Knjižnica za kodiranje in dekodiranje DNS-sporočil v okolju `no_std`, ki je odvisna od `alloc`, ne pa od `serde` in regularnih izrazov. Pokriva glavo sporočila, vpraševalni segment, zapiske o virih, stiskanje imen domen, razdeljevanje predolgih besedil in okvirje s predpono dolžine TCP ter med dekodiranjem strogo omejuje število in smer skokov stiskalnih kazalcev.

## Značilnosti

- Polna podpora tipov `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` in neznanih tipov `Raw`
- Stiskanje imen domen uporablja vgrajeno tabelo s fiksnim kapacitetom sklada, brez preskalne tabele na kupu; stiskanje cilja `SRV` je v skladu z RFC 2782 onemogočeno
- Dekodiranje imen domen zahteva, da kazalci stiskanja strogo kažejo v prejšnje položaje; zavrženi so skoki naprej, samonanašanje, krogi, preseganje omejitve števila skokov, predolge oznake in predolga celotna imena
- Predolgi zapisi `TXT` se samodejno razdelijo in kodirajo glede na največjo dolžino znakovnih segmentov; med dekodiranjem se brez izgub združijo, kar neposredno podpira zapise javnih ključev RSA-2048
- `encode_with_limit` ob prekoračitvi omejitve samodejno povrne nedokončane zapise, nastavi zastavico `TC` in posodobi števec vsakega segmenta
- Na voljo sta funkcija `reverse_owner_key` za ključe v obratnem vrstnem redu v malih tiskanicah in funkcija `normalize_name` za normalizacijo imen, kar olajša urejeno shranjevanje parov ključ–vrednost ter vračanje na predpone z divjimi znaki
- Na voljo sta pomožna funkcija `hinfo_rfc8482` za konstrukcijo ter kodiranje in dekodiranje okvirjev s predpono dolžine TCP

## Uporaba

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalizacija imena domene in ustvarjanje obratnega ključa
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Konstrukcija glave odgovornega sporočila
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Samodejno segmentiranje in kodiranje predolgih TXT, skupaj z HINFO iz RFC 8482 in EDNS0 OPT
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

  // Kodiranje, dekodiranje in ovijanje v okvirje TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Omejitev dolžine sporočila in samodejna nastavitev zastavice TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Opis vmesnikov

### Sporočila in okvirji

- `Message::encode`: kodira celotno DNS-sporočilo in vrne polje bajtov
- `Message::encode_with_limit`: kodira glede na omejitev v bajtih; ob prekoračitvi povrne trenutni zapis, nastavi `TC` in skrajša nadaljnje zapise
- `Message::decode`: po preverjanju dolžine, varnosti kazalcev, meja posameznih zapisov in naknadnih bajtov dekodira v `Message`
- `encode_tcp_frame`: doda dvobajtno predpono dolžine v velikem-endian formatu in zavrže prazna ter predolga sporočila
- `decode_tcp_frame_len`: prebere dvobajtno predpono dolžine v velikem-endian formatu in zavrže skrajšane predpone ter ničelno dolžino
- `hinfo_rfc8482`: konstruira podatkovno polje zapisa `HINFO` s poljem `CPU` = `RFC8482` in praznim poljem `OS`

### Domene in besedilo

- `normalize_name`: preveri dolžino oznak in celotnega imena, odstrani eno končno piko ter pretvori v male ASCII-črke; korenska domena vrne prazen niz
- `reverse_owner_key`: v obratnem vrstnem redu po oznakah izpiše bajte malih ASCII-črk, ločene in zaključene z `\0`; korenska domena vrne prazno polje bajtov
- `encode_txt`: poljubno dolgo bajtovsko rezino razdeli na več znakovnih segmentov s predpono dolžine in jih zapiše v predpomnilnik; prazen vhod zapiše kot en sam ničelni bajt
- `decode_txt`: prebere zaporedne znakovne segmente in jih brez izgub združi v polje bajtov

### Konstante in tipi

- Protokolske konstante: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` ter zastavice glave sporočila `FLAG_*`
- Števniki: `QType`, `RCode`, `RData`, `Error`
- Strukture: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
