# DNS පණිවිඩ රේඛීය ආකෘති කේතනය සහ විකේතනය

`no_std` පරිසරය සඳහා DNS පණිවිඩ කේතන/විකේතන පොත්කමක් වන මෙය `alloc` මත රඳා පවතින අතර `serde` සහ නියමිත ප්‍රකාශන මත රඳා නොපවතී. පණිවිඩ හිස්වැස්ම, ප්‍රශ්න කොටස, සම්පත් වාර්තා, ඩොමේන් නාම සංකෝචනය, අධික දිගු පෙළ කොටස්කරණය සහ TCP දිග-පෙරනිමි ෆ්‍රේම් ආවරණය කරන අතර, විකේතන අදියරේදී සංකෝචන පොයින්ටර් පැනීම් සංඛ්‍යාව සහ දිශාව දැඩිව සීමා කරයි.

## විශේෂාංග

- සම්පූර්ණයෙන් සහාය දක්වන `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` සහ නොදන්නා `Raw` වර්ග
- ඩොමේන් නාම කේතනයේදී තනිකරම ස්ථාවර stack ධාරිතාවක් සහිත සංකෝචන වගුවක් ඇතුළත් වන අතර, heap මත හැෂ් වගුවක් අවශ්‍ය නොවේ. එමෙන්ම RFC 2782 අනුව `SRV` ඉලක්ක ඩොමේන් නාම සඳහා සංකෝචනය අක්‍රිය කරයි
- ඩොමේන් නාම විකේතනයේදී සංකෝචන පොයින්ටර් අනිවාර්යයෙන්ම ඉදිරි දිශාවට පමණක් යොමු විය යුතුය. ඉදිරි පැනීම්, ස්වයං-යොමු, චක්‍ර, සීමාව ඉක්මවන පැනීම්, අධික දිගු ලේබල් සහ අධික දිගු සම්පූර්ණ නාම ප්‍රතික්ෂේප කරයි
- අධික දිගු `TXT` ස්වයංක්‍රීයව අක්ෂර කොටස් සඳහා වූ උපරිම සීමාව අනුව කොටස් කර කේතනය කරන අතර, විකේතනයේදී කිසිදු දත්ත පාඩුවකින් තොරව ආයෙත් එක් කරයි. එමඟින් RSA-2048 පොදු යතුරු වර්ගයේ වාර්තා සෘජුවම සහාය දක්වයි
- `encode_with_limit` සීමාව ඉක්මවන විට අසම්පූර්ණ වාර්තා ස්වයංක්‍රීයව ආපසු හරවා, `TC` සංඥාව සක්‍රිය කර සෑම කොටසක ගණනාව යාවත්කාලීන කරයි
- `reverse_owner_key` ප්‍රතිලෝම කුඩා අකුරු යතුර සහ `normalize_name` සමානීකරණ ශ්‍රිත සපයයි. මෙය ක්‍රමානුකූල යතුරු-අගය ගබඩා කිරීම සහ වයිල්ඩ්කාඩ් පෙරහුරු ආපසු හැරීමට පහසුකම් සලසයි
- `hinfo_rfc8482` සහායක නිර්මාණ ශ්‍රිත සහ TCP දිග-පෙරනිමි ෆ්‍රේම් කේතන/විකේතන ශ්‍රිත සපයයි

## භාවිතය

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // ඩොමේන් නාම සමානීකරණය සහ ප්‍රතිලෝම යතුරු නිර්මාණය
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // ප්‍රතිචාර පණිවිඩ හිස්වැස්ම නිර්මාණය කිරීම
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // අධික දිගු TXT ස්වයංක්‍රීය කොටස්කරණ කේතනය, RFC 8482 HINFO සහ EDNS0 OPT සමඟ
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

  // කේතනය/විකේතනය සහ TCP ෆ්‍රේම් ආවරණය
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // පණිවිඩ දිග සීමා කිරීම සහ ස්වයංක්‍රීයව TC සංඥාව සක්‍රිය කිරීම
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## අතුරුමුහුණත් විස්තර

### පණිවිඩ සහ ෆ්‍රේම්

- `Message::encode`: සම්පූර්ණ DNS පණිවිඩය කේතනය කර බයිට් ඇරේ එකක් ලෙස ආපසු ලබා දෙයි
- `Message::encode_with_limit`: බයිට් උපරිම සීමාව අනුව කේතනය කරයි. සීමාව ඉක්මවන විට වත්මන් වාර්තාව ආපසු හරවා, `TC` සංඥාව සක්‍රිය කර අනතුරු වාර්තා කපා දමයි
- `Message::decode`: දිග, පොයින්ටර් ආරක්ෂාව, සෑම වාර්තා කොටසක සීමා සහ අනුබද්ධ බයිට් පරීක්ෂා කර, `Message` වශයෙන් විකේතනය කරයි
- `encode_tcp_frame`: බයිට් දෙකක මහා-අන්ත දිග-පෙරනිමියක් එක් කරයි. හිස් පණිවිඩ සහ අධික දිගු පණිවිඩ ප්‍රතික්ෂේප කරයි
- `decode_tcp_frame_len`: බයිට් දෙකක මහා-අන්ත දිග-පෙරනිමිය කියවයි. කපා දැමුණු පෙරනිමි සහ ශුන්‍ය දිග ප්‍රතික්ෂේප කරයි
- `hinfo_rfc8482`: `CPU` වශයෙන් `RFC8482` සහ `OS` හිස් වන `HINFO` වාර්තා පැකට් එකක් නිර්මාණය කරයි

### ඩොමේන් නාම සහ පෙළ

- `normalize_name`: ලේබල් සහ සම්පූර්ණ නාමයේ දිග පරීක්ෂා කර, අවසානයේ ඇති එකම ලකුණු ලක්ෂ්‍යය ඉවත් කර ASCII කුඩා අකුරු බවට පරිවර්තනය කරයි. මූල ඩොමේන් නාමයක් සඳහා හිස් පෙළක් ආපසු ලබා දෙයි
- `reverse_owner_key`: ලේබල් ප්‍රතිලෝම අනුපිළිවෙළින් ASCII කුඩා අකුරු බයිට් ලෙස නිකුත් කර, `\0` මඟින් වෙන් කර අවසානයේද එක් කරයි. මූල ඩොමේන් නාමයක් සඳහා හිස් බයිට් ඇරේ එකක් ආපසු ලබා දෙයි
- `encode_txt`: ඕනෑම දිගක් සහිත බයිට් ස්ලයිස් එකක් දිග-පෙරනිමි සහිත අක්ෂර කොටස් කිහිපයකට බෙදා බෆරයකට ලියයි. හිස් ආදානයක් සඳහා ශුන්‍ය බයිට් එකක් ලියයි
- `decode_txt`: අනුක්‍රමික අක්ෂර කොටස් කියවා කිසිදු දත්ත පාඩුවකින් තොරව බයිට් ඇරේ එකක් ලෙස ආයෙත් එක් කරයි

### නියත සහ වර්ග

- ප්‍රොටෝකෝල නියත: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` සහ පණිවිඩ හිස්වැස්මේ සංඥා `FLAG_*`
- ගණනාත්මක වර්ග: `QType`, `RCode`, `RData`, `Error`
- සැලසුම්: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
