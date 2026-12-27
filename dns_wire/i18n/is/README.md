# Línuformskóðun og -aðkóðun DNS-skilaboða

DNS-skilaboðakóðunar- og -aðkóðunarbiblótek fyrir `no_std` umhverfi, byggir á `alloc`, án `serde` eða reglulegra segða. Fær yfir skilaboðahaus, spurningshluta, frumgripa, dómennafnþjöktun, yfirhámarks textaskipti og TCP lengdarfornumma-rámar, og takmarkar strönglega skrefafjölda og stefnu þjöktunartvíta í aðkóðun.

## Eiginleikar

- Fullur stuðningur við `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` og óþekktar tegundir `Raw`
- Dómennafnkóðun með innbyggtum fastum staðskrun þjöktunartafla, án stafla-hasjtafla, og samkvæmt RFC 2782 er þjöktun óheimil fyrir `SRV` markmiðsdómennöfn
- Dómennafnaaðkóðun krefst þess að þjöktunartvítar séu strönglega framarvísar; framskref, sjálfvísun, hringar, skref yfir hámark, oflong merki og oflong full nöfn eru hulin
- Oflang `TXT` er sjálfkrafa skipt í hluta að hámarki stafahluta við kóðun og sameindirðuð án tap við aðkóðun, og styður beint RSA-2048 opna lykla eða svipaða frumgripa
- `encode_with_limit` hleypur sjálfkrafa til baka ófullkomna skrá við hámarksofsog, setur `TC`-merki og uppfærir teljara hvers hluta
- Tilbúin `reverse_owner_key` öfug röð minnst afurðar og `normalize_name` staðlaðisfall, auðveldar röðuðum lykil-gildi geymslu og villumerki undanstaðlits
- Tilbúið `hinfo_rfc8482` aukið útfæra og TCP lengdarfornumma-ráma kóðun og aðkóðun

## Notkun

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Dómennafnstöðlan og öfug lykilgerð
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Útfæra skilaboðahaus svar
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Oflangur TXT sjálfkrafi skiptur í hluta, með RFC 8482 HINFO og EDNS0 OPT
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

  // Kóðun, aðkóðun og TCP rammahögg
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Takmarka skilaboðalengd og sjálfkúða TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Gagnflutningslýsing

### Skilaboð og rámar

- `Message::encode`: kóðar fullkomið DNS-skilaboð og skilar blöðarefli
- `Message::encode_with_limit`: kóðar með byltamark, hleypur til baka núverandi skrá við yfirfram, setur `TC` og klippar næstu skrár
- `Message::decode`: athugar lengd, vísaöryggi, mörk skráa í hverjum hluta og eftirfylgjandi blöð, og aðkóðar í `Message`
- `encode_tcp_frame`: bæti við tveggja blöða stórsíða lengdarfornumma, hylji tóm skilaboð og oflong skilaboð
- `decode_tcp_frame_len`: les tveggja blöða stórsíða lengdarfornumma, hylji klippt fornumma og núll-lengd
- `hinfo_rfc8482`: útfærir `HINFO` frumgripa-pákall með `CPU` sem `RFC8482` og `OS` tautt

### Dómennöfn og texti

- `normalize_name`: athugar lengd merkja og fulls nafns, fjarlægir einn stungu aftan á og breytir í ASCII minnst afurð, rótardómenni skilar tómari
- `reverse_owner_key`: gefur út ASCII minnst afurð blöð í öfugri röð merkja og skilgreindur með `\0`, rótardómenni skilar tómu blöðarefli
- `encode_txt`: skiptir byltasnið af hvaða lengd sem er í fjölstaða lengdarfornumma hluta og skrifar í buffert, tómar inntök skrifar eitt núllblöð
- `decode_txt`: les samfelgða hluta og sameindirðuð án tap í blöðarefli

### Fastar og gerðir

- Staðlaðir fastar: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` og skilaboðahaus-flagga `FLAG_*`
- Töflugerðir: `QType`, `RCode`, `RData`, `Error`
- Skipulagsgerðir: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
