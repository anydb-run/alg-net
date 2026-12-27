# DNS: fhoirmiú agus déchódú foirmiú líne pacáistí

Leabharlann chun pacáistí DNS a fhoirmiú agus a dhéchódú i dtimpeallacht `no_std`, ag brath ar `alloc` ach gan `serde` ná slonnanna rialta. Clúdaíonn sé ceannairí, ranna ceisteanna, taifeadtaí acmhainní, comhbhrú ainmneacha domhain, roinnt téacsanna rófhada agus frámaí le réimse fad TCP, agus srianann sé go docht líon na léimí agus an treo a dtugann puntairí comhbhrúite le linn déchódaithe.

## Gnéithe

- Tacaíocht iomlán do `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` agus an cineál anaithnid `Raw`
- Tá tábla comhbhrú staca le toilleadh seasta ionsuite do chódú ainmneacha domhain, gan ghá le tábla hash ar an stóras; de réir RFC 2782, cuirtear cosc ar chomhbhrú ainmneacha sprioc `SRV`
- Géaraíonn déchódú ainmneacha domhain go gcaithfidh puntairí comhbhrúite tagairt chun tosaigh go docht; diúltófar do léim chun cinn, tagairtí féin, timthriallta, líon léim rófhada, lipéid rófhada agus ainmneacha iomlána rófhada
- Roinntear `TXT` rófhada go huathoibríoch ina ranna carachtair de réir na teorann uasta, agus comhcheanglaítear iad gan chailliúint le linn déchódaithe, rud a thacaíonn go díreach le taifeadtaí eochair phoiblí RSA-2048
- Nuair a sháraítear an teorainn in `encode_with_limit`, aisghabhítear an taifead neamhiomlán go huathoibríoch, cuirtear an comhartha `TC` agus nuashonraítear cuntais gach rann
- Cuirtear `reverse_owner_key` ar fáil chun eochair íslithe a tháirgeadh trí lipéid a chur in ord inbhéartach, agus `normalize_name` chun ainmneacha a chaighdeánú, rud a éascaíonn stóráil eochair-luach in ord agus cúlú ó réamhfhocail uileghabhála
- Cuirtear `hinfo_rfc8482` ar fáil chun cabhrú le taifeadtaí a thógáil, chomh maith le foirmiú agus déchódú frámaí le réimse fad TCP

## Úsáid

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Caighdeánú ainmneacha domhain agus giniúint eochair inbhéartach
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Tógáil cheannairí an fhreagairt
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Códú uathoibríoch `TXT` rófhada ina ranna, le `HINFO` de réir RFC 8482 agus `EDNS0 OPT`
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

  // Foirmiú agus déchódú, agus pacáistiú i bhfrámaí TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Srianadh fad an phacáiste agus an comhartha `TC` a chur go huathoibríoch
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Míniú ar na comhéadain

### Pacáistí agus frámaí

- `Message::encode`: Pacáiste DNS iomlán a fhoirmiú agus suimeán baití a thabhairt ar ais
- `Message::encode_with_limit`: Pacáiste a fhoirmiú de réir teorainn baití; má sháraítear í, aisghabháil an taifead reatha, cuir `TC` agus gearr na taifeadtaí ina dhiaidh
- `Message::decode`: Fíorú fad, sábháilteacht puntairí, teorainneacha ranna agus baití fanaid, agus ansin é a dhéchódú ina `Message`
- `encode_tcp_frame`: Réimse fad dhá bhaiti mórchóidithe a chur leis; diúltófar do phacáistí folmha nó rófhada
- `decode_tcp_frame_len`: Réimse fad dhá bhaiti mórchóidithe a léamh; diúltófar do réimsí gearrtha nó d'fhad nialasach
- `hinfo_rfc8482`: Barrachta taifeadta `HINFO` a thógáil ina bhfuil `CPU` mar `RFC8482` agus `OS` folamh

### Ainmneacha domhain agus téacs

- `normalize_name`: Fíorú lipéid agus fad an ainm iomláin, pointe deiridh aonair a bhaint agus é a thiontú ina litreacha beaga ASCII; thugtar stréang folamh ar ais do dhomhan an bhreisimh
- `reverse_owner_key`: Baití ASCII íslithe a thabhairt ar ais de réir lipéid in ord inbhéartach, agus iad a scaradh agus a chríochnú le `\0`; thugtar suimeán baití folamh ar ais do dhomhan an bhreisimh
- `encode_txt`: Slice baití d'aon fhad a roinnt ina ranna carachtair le réimsí fad agus iad a scríobh isteach i mbuíocair; má tá an t-ionchur folamh, scríobhtar baití nialasach amháin
- `decode_txt`: Ranna carachtair leantacha a léamh agus iad a chomhcheangal gan chailliúint ina suimeán baití

### Tairisigh agus cineálacha

- Tairisigh an phrotacail: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` agus comharthaí ceannairí `FLAG_*`
- Cineálacha enum: `QType`, `RCode`, `RData`, `Error`
- Cineálacha structúir: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
