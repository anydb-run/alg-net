# Kodiranje i dekodiranje DNS poruka u formatu linije

Knjiga za kodiranje i dekodiranje DNS poruka u okruženju `no_std`, ovisi o `alloc`, ne ovisi o `serde` ni regularnim izrazima. Obuhvaća zaglavlje poruke, dio s upitima, resurse zapisa, kompresiju domenskih imena, razbijanje predugih tekstualnih podataka na segmente i okvir s prefiksom duljine za TCP, a tijekom dekodiranja strogo ograničava broj skokova i smjer kompresijskih pokazivača.

## Značajke

- Potpuna podrška za `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` i nepoznate tipove `Raw`
- Kodiranje domenskih imena uključuje kompresijsku tablicu s fiksnim kapacitetom na steku, bez potrebe za hash-tablicom na hrpi, a prema RFC 2782 kompresija je onemogućena za ciljna domenska imena `SRV`
- Dekodiranje domenskih imena zahtijeva da kompresijski pokazivači strogo upućuju unaprijed; odbacuju se skokovi unazad, samoreferencije, ciklusi, prekoračenje granice skokova, predugačke oznake i predugačka puna imena
- Predugi `TXT` automatski se kodira razbijanjem na segmente prema gornjoj granici znakova, a pri dekodiranju se bez gubitka podataka spajaju, izravno podržavajući zapise poput RSA-2048 javnih ključeva
- `encode_with_limit` pri prekoračenju granice automatski poništava nedovršene zapise, postavlja zastavicu `TC` i ažurira brojače za svaki segment
- Dostavljaju se funkcija `reverse_owner_key` za obrnuti ključ u malim slovima i `normalize_name` za normalizaciju, što olakšava pohranu ključ-vrijednost po redu te povlačenje prema prefiksu s omilom
- Dostavljaju se `hinfo_rfc8482` za pomoćnu konstrukciju te kodiranje i dekodiranje okvira s prefiksom duljine za TCP

## Upotreba

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalizacija domenskog imena i generiranje obrnutog ključa
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Konstrukcija zaglavlja odgovora
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Automatsko segmentiranje i kodiranje predugog TXT-a, uz RFC 8482 HINFO i EDNS0 OPT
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

  // Kodiranje, dekodiranje i omotavanje u TCP okvire
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Ograničavanje duljine poruke i automatsko postavljanje TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Opis sučelja

### Poruke i okviri

- `Message::encode`: kodira cjelovitu DNS poruku i vraća niz bajtova
- `Message::encode_with_limit`: kodira poruku prema gornjoj granici u bajtovima; pri prekoračenju poništava trenutačni zapis, postavlja `TC` i prekida sljedeće zapise
- `Message::decode`: provjerava duljinu, sigurnost pokazivača, granice pojedinačnih zapisa i prateće bajtove, a zatim dekodira poruku u `Message`
- `encode_tcp_frame`: dodaje dvobajtni big-endian prefiks duljine i odbacuje prazne ili predugačke poruke
- `decode_tcp_frame_len`: čita dvobajtni big-endian prefiks duljine i odbacuje skraćene prefikse te nultu duljinu
- `hinfo_rfc8482`: konstruira sadržaj `HINFO` zapisa s `CPU`-om `RFC8482` i praznim `OS`-om

### Domena i tekst

- `normalize_name`: provjerava duljinu oznaka i punog imena, uklanja pojedinačnu završnu točku te pretvara ime u ASCII male slove; za korijensku domenu vraća prazan niz
- `reverse_owner_key`: izbacuje ASCII male slove oznaka obrnutim redoslijedom, razdvojene i završene znakom `\0`; za korijensku domenu vraća prazan niz bajtova
- `encode_txt`: razbija proizvoljan niz bajtova na više znakovnih segmenata s prefiksom duljine i zapisuje ih u predmemoriju; prazan ulaz dovodi do zapisivanja jednog nultog bajta
- `decode_txt`: čita uzastopne znakovne segmente i bez gubitka podataka spaja ih u niz bajtova

### Konstante i tipovi

- Protokolske konstante: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` te zastavice zaglavlja poruke `FLAG_*`
- Enumeracijski tipovi: `QType`, `RCode`, `RData`, `Error`
- Strukture: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
