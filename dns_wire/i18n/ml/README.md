# DNS പേയമെസേജ് ലൈൻ ഫോർമാറ്റ് എൻകോഡിങ്-ഡീകോഡിങ്

`no_std` പരിതഃസ്ഥിതിയിലുള്ള DNS പേയമെസേജ് എൻകോഡിങ്-ഡീകോഡിങ് ലൈബ്രറി; `alloc`-നെ ആശ്രയിക്കുന്നു, `serde`-യെയും റെഗുലർ എക്സ്പ്രഷനുകളെയും ആശ്രയിക്കുന്നില്ല. മെസേജ് ഹെഡർ, പ്രശ്നഭാഗം, റിസോഴ്‌സ് റെക്കോർഡുകൾ, ഡൊമെയ്ൻ കമ്പ്രഷൻ, അതിദീർഘ ടെക്സ്റ്റ് സെഗ്‌മെന്റേഷൻ, TCP ദൈർഘ്യ പ്രീഫിക്സ് ഫ്രെയിം എന്നിവ ഉൾക്കൊള്ളുന്നു; ഡീകോഡിങ് ഘട്ടത്തിൽ കമ്പ്രഷൻ പോയിന്റർ ജമ്പുകളുടെ എണ്ണവും ദിശയും കർശനമായി പരിമിതപ്പെടുത്തുന്നു.

## സവിശേഷതകൾ

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` എന്നിവയും അജ്ഞാത ടൈപ്പായ `Raw`-ഉം പൂർണമായി പിന്തുണയ്ക്കുന്നു
- ഡൊമെയ്ൻ എൻകോഡിങ്ങിൽ ഹീപ്പിലെ ഹാഷ് ടേബിൾ ആവശ്യമില്ലാത്ത, സ്ഥിരം സ്റ്റാക്ക് ശേഷിയുള്ള കമ്പ്രഷൻ ടേബിൾ ഉൾക്കൊള്ളുന്നു; കൂടാതെ RFC 2782 പ്രകാരം `SRV` ലക്ഷ്യ ഡൊമെയ്നുകളിൽ കമ്പ്രഷൻ നിഷേധിക്കുന്നു
- ഡൊമെയ്ൻ ഡീകോഡിങ്ങിൽ കമ്പ്രഷൻ പോയിന്ററുകൾ കർശനമായി മുന്നോട്ടുള്ള ദിശയിലേക്ക് മാത്രം സൂചിപ്പിക്കണം; മുൻനോട്ട ജമ്പുകൾ, സ്വയം-അവലംബനം, ലൂപ്പുകൾ, പരിധിക്കപ്പുറമുള്ള ജമ്പുകൾ, അതിദീർഘ ലേബലുകൾ, അതിദീർഘ പൂർണനാമങ്ങൾ എന്നിവ നിരസിക്കുന്നു
- അതിദീർഘ `TXT` റെക്കോർഡുകൾ അക്ഷര സെഗ്‌മെന്റുകളുടെ പരമാവധി അടിസ്ഥാനമാക്കി സ്വയമേവ വിഭജിച്ച് എൻകോഡ് ചെയ്യുന്നു; ഡീകോഡിങ്ങിൽ നഷ്ടമില്ലാതെ വീണ്ടും ഒന്നിപ്പിക്കുന്നതിനാൽ RSA-2048 പബ്ലിക്-കീ റെക്കോർഡുകൾ നേരിട്ട് പിന്തുണയ്ക്കുന്നു
- `encode_with_limit` പരിധി ലംഘിക്കുമ്പോൾ പൂർത്തിയാകാത്ത റെക്കോർഡുകൾ സ്വയമേവ റോൾബാക്ക് ചെയ്ത് `TC` ഫ്ലാഗ് സജ്ജമാക്കുകയും ഓരോ സെഗ്‌മെന്റിന്റെയും എണ്ണം അപ്ഡേറ്റ് ചെയ്യുകയും ചെയ്യുന്നു
- `reverse_owner_key` എന്ന തിരിച്ചുവായിച്ച് ചെറിയക്ഷര കീയും `normalize_name` എന്ന നോർമലൈസേഷൻ ഫങ്ഷനും ലഭ്യമാക്കുന്നു; ക്രമബദ്ധമായ കീ-വാല്യൂ സ്റ്റോറേജിനും വൈൽഡ്‌കാർഡ് പ്രീഫിക്സ് റിട്ടേർനിനും ഇവ സഹായിക്കുന്നു
- `hinfo_rfc8482` സഹായക നിർമാണവും TCP ദൈർഘ്യ പ്രീഫിക്സ് ഫ്രെയിമിന്റെ എൻകോഡിങ്-ഡീകോഡിങ്ങും ലഭ്യമാക്കുന്നു

## ഉപയോഗം

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // ഡൊമെയ്ൻ നോർമലൈസേഷനും തിരിച്ചുവായിച്ച് ചെറിയക്ഷര കീ നിർമാണവും
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // പ്രതികരണ മെസേജ് ഹെഡർ നിർമാണം
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // അതിദീർഘ TXT സ്വയമേവ സെഗ്‌മെന്റ് ചെയ്ത് എൻകോഡ് ചെയ്യൽ; RFC 8482 HINFO-യും EDNS0 OPT-ഉം ഉൾപ്പെടുത്തൽ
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

  // എൻകോഡിങ്-ഡീകോഡിങ്ങും TCP ഫ്രെയിം എൻകാപ്സുലേഷനും
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // പേയമെസേജിന്റെ ദൈർഘ്യം പരിമിതപ്പെടുത്തി `TC` സ്വയമേവ സജ്ജമാക്കൽ
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## ഇന്റർഫേസ് വിശദീകരണം

### പേയമെസേജുകളും ഫ്രെയിമുകളും

- `Message::encode`: പൂർണ DNS പേയമെസേജ് എൻകോഡ് ചെയ്ത് ബൈറ്റ് അറേ തിരികെ നൽകുന്നു
- `Message::encode_with_limit`: ബൈറ്റ് പരിധിക്കനുസരിച്ച് എൻകോഡ് ചെയ്യുന്നു; പരിധി ലംഘിക്കുമ്പോൾ നിലവിലെ റെക്കോർഡ് റോൾബാക്ക് ചെയ്ത് `TC` സജ്ജമാക്കുകയും തുടർന്നുള്ള റെക്കോർഡുകൾ ട്രങ്കേറ്റ് ചെയ്യുകയും ചെയ്യുന്നു
- `Message::decode`: ദൈർഘ്യം, പോയിന്റർ സുരക്ഷ, ഓരോ റെക്കോർഡിന്റെയും അതിരുകൾ, തുടർച്ചയായ ബൈറ്റുകൾ എന്നിവ പരിശോധിച്ചശേഷം `Message` ആയി ഡീകോഡ് ചെയ്യുന്നു
- `encode_tcp_frame`: രണ്ട് ബൈറ്റ് ബിഗ്-എൻഡിയൻ ദൈർഘ്യ പ്രീഫിക്സ് ചേർക്കുന്നു; ശൂന്യ പേയമെസേജുകളെയും അതിദീർഘ പേയമെസേജുകളെയും നിരസിക്കുന്നു
- `decode_tcp_frame_len`: രണ്ട് ബൈറ്റ് ബിഗ്-എൻഡിയൻ ദൈർഘ്യ പ്രീഫിക്സ് വായിക്കുന്നു; അപൂർണമായ പ്രീഫിക്സുകളെയും ശൂന്യ ദൈർഘ്യത്തെയും നിരസിക്കുന്നു
- `hinfo_rfc8482`: `CPU` `RFC8482` ആയും `OS` ശൂന്യമായും ഉള്ള `HINFO` റെക്കോർഡ് പേലോഡ് നിർമിക്കുന്നു

### ഡൊമെയ്നുകളും ടെക്സ്റ്റും

- `normalize_name`: ലേബലുകളുടെയും പൂർണനാമങ്ങളുടെയും ദൈർഘ്യം പരിശോധിച്ച് ഒറ്റ അവസാന പോയിന്റ് നീക്കുകയും ASCII ചെറിയക്ഷരങ്ങളാക്കി പരിവർത്തനം ചെയ്യുകയും ചെയ്യുന്നു; റൂട്ട് ഡൊമെയ്ൻ ശൂന്യ സ്ട്രിങ് തിരികെ നൽകുന്നു
- `reverse_owner_key`: ലേബലുകൾ തിരിച്ചുവായിച്ച് ASCII ചെറിയക്ഷര ബൈറ്റുകളായി, `\0` ഉപയോഗിച്ച് വേർതിരിച്ചും അവസാനിപ്പിച്ചും പുറത്തുവിടുന്നു; റൂട്ട് ഡൊമെയ്ൻ ശൂന്യ ബൈറ്റ് അറേ തിരികെ നൽകുന്നു
- `encode_txt`: ഏത് ദൈർഘ്യമുള്ള ബൈറ്റ് സ്ലൈസിനെയും ദൈർഘ്യ പ്രീഫിക്സോടുകൂടിയ അക്ഷര സെഗ്‌മെന്റുകളായി വിഭജിച്ച് ബഫറിൽ എഴുതുന്നു; ശൂന്യ ഇൻപുട്ട് ഒരൊറ്റ ശൂന്യ ബൈറ്റായി എഴുതുന്നു
- `decode_txt`: തുടർച്ചയായ അക്ഷര സെഗ്‌മെന്റുകൾ വായിച്ച് നഷ്ടമില്ലാതെ ബൈറ്റ് അറേയായി വീണ്ടും ഒന്നിപ്പിക്കുന്നു

### സ്ഥിരങ്ങളും ടൈപ്പുകളും

- പ്രോട്ടോക്കോൾ സ്ഥിരങ്ങൾ: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` എന്നിവയും മെസേജ് ഹെഡറിലെ ഫ്ലാഗുകൾ `FLAG_*`-ഉം
- എന്യൂമറേറ്റഡ് ടൈപ്പുകൾ: `QType`, `RCode`, `RData`, `Error`
- സ്ട്രക്ചറുകൾ: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
