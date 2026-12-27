# DNS pranešimo laidinio formato kodavimas ir dekodavimas

`no_std` aplinkos DNS pranešimo kodavimo ir dekodavimo biblioteka, kuri naudoja `alloc`, bet ne `serde` ir reguliaruosius reikškininkus. Apima pranešimo antraštę, klausimo segmentą, išteklių įrašus, domeno pavadinimo suspaudimą, per ilgo teksto segmentavimą bei TCP ilgio prefikso rėmus; dekodavimo etape griežtai riboja suspaudimo rodyklių šuolių skaičių ir krypčių kryptį.

## Savybės

- Visiškai palaiko `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` ir nežinomų tipų `Raw`
- Domeno pavadinimo kodavime įterpta fiksuotos eilės talpos suspaudimo lentelė, nereikalaujanti krūvinių srities hošinio lentelės; pagal RFC 2782 `SRV` tikslinio domeno pavadinimo suspaudimas draudžiamas
- Domeno pavadinimo dekodavime suspaudimo rodyklės privalo griežtai nurodyti anksčiau esančias padėtis; atmetami pirmyn besikreipiantys šuoliai, savi-rodyklės, ciklai, viršytas šuolių skaičius, per ilgos etiketės ir per ilgas pilnas pavadinimas
- Per ilgas `TXT` įrašas automatiškai skaidomas kodavimui pagal charakterių segmento ribą; dekoduojant be praradimų sujungiamas, tiesiogiai palaikant RSA-2048 viešojo raktų tipo įrašus
- `encode_with_limit` viršijus limitą automatiškai atšaukia neišbaigtus įrašus, nustato `TC` žymenėlę ir atnaujina kiekvieno segmento skaitiklius
- Pateikiamos `reverse_owner_key` atvirkštvės tvarkos mažosiomis raidėmis raktas ir `normalize_name` normalizavimo funkcija, palengvinančios tvarkytą raktų–reikšmių saugyklą ir laukinių simbolių priešprefiksio grąžinimą
- Pateikiama `hinfo_rfc8482` pagalbinė konstrukcija bei TCP ilgio prefikso rėmų kodavimas ir dekodavimas

## Naudojimas

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Domeno pavadinimo normalizavimas ir atvirkštinio rakto generavimas
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Atsakymo pranešimo antrašties konstravimas
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Per ilgo TXT automatinis segmentavimo kodavimas, su RFC 8482 HINFO ir EDNS0 OPT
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

  // Kodavimas ir dekodavimas bei TCP rėmo apvyniojimas
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Pranešimo ilgio ribojimas ir automatinis TC nustatymas
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Sąsajos aprašymas

### Pranešimai ir rėmai

- `Message::encode`: koduoja pilną DNS pranešimą ir grąžina baitų masyvą
- `Message::encode_with_limit`: koduoja pagal baitų ribą; viršijus ribą atšaukia dabartinį įrašą, nustato `TC` ir nukerpia vėlesnius įrašus
- `Message::decode`: patikrina ilgį, rodyklių saugumą, kiekvieno segmento įrašų ribas ir pabaiginius baitus, tada dekoduoja į `Message`
- `encode_tcp_frame`: prideda dviejų baitų big-endian ilgio prefiksą, atmeta tuščius ir per ilus pranešimus
- `decode_tcp_frame_len`: skaito dviejų baitų big-endian ilgio prefiksą, atmeta nukirptą prefiksą ir nulinį ilgį
- `hinfo_rfc8482`: sukuria `HINFO` įrašo krauną, kurioje `CPU` – `RFC8482`, o `OS` – tuščia

### Domeno pavadinimas ir tekstas

- `normalize_name`: patikrina etiketės ir pilno pavadinimo ilgį, pašalina vieną galutinį tašką ir konvertuoja į ASCII mažąsias raides; šakninis domenas grąžina tuščią eilutę
- `reverse_owner_key`: atvirkštvine etiketių tvarka išveda ASCII mažuosius baitus, juos skiriant ir baigiant `\0`; šakrinis domenas grąžina tuščią baitų masyvą
- `encode_txt`: bet koks ilgio baitų pjūvį padalija į kelis ilgio prefikso charakterių segmentus ir rašo į buferį; tuščia įvestis užrašo vieną nulinį baitą
- `decode_txt`: skaito nuoseginius charakterių segmentus ir be praradimų sujungia į baitų masyvą

### Konstantos ir tipai

- Protokolo konstantos: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` bei pranešimo antraštės žymenėlės `FLAG_*`
- Enumeracijos tipai: `QType`, `RCode`, `RData`, `Error`
- Struktūros: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
