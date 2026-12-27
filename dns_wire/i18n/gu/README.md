# DNS પેકેટ લાઇન-ફોર્મેટ એન્કોડિંગ-ડિકોડિંગ

`no_std` વાતાવરણ માટેનું DNS પેકેટ એન્કોડિંગ-ડિકોડિંગ લાઇબ્રેરી, જે `alloc` પર નિર્ભર છે અને `serde` તથા રેગ્યુલર એક્સપ્રેશન પર નિર્ભર નથી. આ લાઇબ્રેરી મેસેજ હેડર, પ્રશ્ન સેક્શન, રિસોર્સ રેકોર્ડ, ડોમેન નેમ કમ્પ્રેશન, અતિલાંબ ટેક્સ્ટના સેગમેન્ટ અને TCP લંબાઈ-પ્રીફિક્સ ફ્રેમને આવરી લે છે; ડિકોડિંગ દરમિયાન કમ્પ્રેશન પોઇન્ટરના જમ્પની સંખ્યા અને દિશાને કડક રીતે મર્યાદિત કરવામાં આવે છે.

## સુવિધાઓ

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` અને અજાણા પ્રકાર `Raw`નું સંપૂર્ણ સમર્થન
- ડોમેન નેમ એન્કોડિંગમાં સ્થિર સ્ટૅક ક્ષમતાવાળી કમ્પ્રેશન ટેબલ અંતર્નિહિત છે, જેથી હીપ પર હેશ ટેબલની જરૂર પડતી નથી; વળી RFC 2782 અનુસાર `SRV`ના ટાર્ગેટ ડોમેન નેમ માટે કમ્પ્રેશન અક્ષમ કરવામાં આવે છે
- ડોમેન નેમ ડિકોડિંગમાં કમ્પ્રેશન પોઇન્ટરને કડકપણે આગળની તરફ સંકેત કરવો ફરજિયાત છે; પાછળનો જમ્પ, સ્વ-સંદર્ભ, લૂપ, મર્યાદા પાર કરતા જમ્પ, અતિલાંબ લેબલ અને અતિલાંબ સંપૂર્ણ નેમ નકારી કાઢવામાં આવે છે
- અતિલાંબ `TXT`ને ઓટોમેટિક રીતે અક્ષર-સેગમેન્ટની મહત્તમ લંબાઈ અનુસાર વિભાજિત કરીને એન્કોડ કરવામાં આવે છે અને ડિકોડિંગ દરમિયાન તેને વિનાનુકૂળતા સાથે ફરી જોડવામાં આવે છે; આ રીતે RSA-2048 પબ્લિક-કી પ્રકારના રેકોર્ડને સીધું સમર્થન મળે છે
- `encode_with_limit` લંબાઈની મર્યાદા પાર થાય ત્યારે અપૂર્ણ રેકોર્ડને ઓટોમેટિક રીતે પાછું ખેંચે છે, `TC` ફ્લેગ સેટ કરે છે અને દરેક સેગમેન્ટની ગણતરી અપડેટ કરે છે
- `reverse_owner_key` દ્વારા ઊલટાક્રમમાં લોઅરકેસ કી અને `normalize_name` દ્વારા નોર્મલાઇઝ્ડ નેમ પૂરા પાડે છે, જેથી ક્રમબદ્ધ કી-વેલ્યૂ સ્ટોરેજ અને વાઇલ્ડકાર્ડ પ્રીફિક્સ ફોલબેક સરળ બને છે
- `hinfo_rfc8482` દ્વારા સહાયક કન્સ્ટ્રક્શન તથા TCP લંબાઈ-પ્રીફિક્સ ફ્રેમનું એન્કોડિંગ-ડિકોડિંગ પૂરા પાડે છે

## ઉપયોગ

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // ડોમેન નેમ નોર્મલાઇઝેશન અને ઊલટાક્રમ કીનું નિર્માણ
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // પ્રતિભાવ મેસેજ હેડરનું નિર્માણ
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // અતિલાંબ TXTનું ઓટોમેટિક સેગમેન્ટ એન્કોડિંગ, RFC 8482 HINFO અને EDNS0 OPT સાથે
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

  // એન્કોડિંગ-ડિકોડિંગ અને TCP ફ્રેમ એનકેપ્સ્યુલેશન
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // પેકેટની લંબાઈ મર્યાદિત કરવી અને ઓટોમેટિક રીતે TC સેટ કરવો
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## ઇન્ટરફેસ વિવરણી

### પેકેટ અને ફ્રેમ

- `Message::encode`: સંપૂર્ણ DNS પેકેટને એન્કોડ કરીને બાઇટ એરે પરત કરે છે
- `Message::encode_with_limit`: બાઇટની મહત્તમ લંબાઈ અનુસાર એન્કોડ કરે છે; મર્યાદા પાર થાય ત્યારે ચાલુ રેકોર્ડને પાછું ખેંચે છે, `TC` સેટ કરે છે અને ત્યાર પછીના રેકોર્ડને કાપી નાખે છે
- `Message::decode`: લંબાઈ, પોઇન્ટરની સુરક્ષા, દરેક રેકોર્ડની સીમા અને અંતિમ બાઇટની ચકાસણી કરીને તેને `Message`માં ડિકોડ કરે છે
- `encode_tcp_frame`: બે-બાઇટ બિગ-એન્ડિયન લંબાઈ-પ્રીફિક્સ ઉમેરે છે અને ખાલી તથા અતિલાંબ પેકેટને નકારી કાઢે છે
- `decode_tcp_frame_len`: બે-બાઇટ બિગ-એન્ડિયન લંબાઈ-પ્રીફિક્સ વાંચે છે અને અધૂરા પ્રીફિક્સ તથા શૂન્ય લંબાઈને નકારી કાઢે છે
- `hinfo_rfc8482`: `CPU`ને `RFC8482` અને `OS`ને ખાલી રાખીને `HINFO` રેકોર્ડનું પેલોડ બનાવે છે

### ડોમેન નેમ અને ટેક્સ્ટ

- `normalize_name`: લેબલ અને સંપૂર્ણ નેમની લંબાઈની ચકાસણી કરે છે, એકમાત્ર અંતિમ ડોટ દૂર કરે છે અને તેને ASCII લોઅરકેસમાં રૂપાંતરિત કરે છે; રૂટ ડોમેન નેમ માટે ખાલી સ્ટ્રિંગ પરત કરે છે
- `reverse_owner_key`: લેબલના ઊલટાક્રમમાં ASCII લોઅરકેસ બાઇટ આઉટપુટ કરે છે અને તેમને `\0`થી અલગ કરે છે તથા અંતે `\0` ઉમેરે છે; રૂટ ડોમેન નેમ માટે ખાલી બાઇટ એરે પરત કરે છે
- `encode_txt`: ઇચ્છિત લંબાઈના બાઇટ સ્લાઇસને અનેક લંબાઈ-પ્રીફિક્સવાળા અક્ષર-સેગમેન્ટમાં વિભાજિત કરીને બફરમાં લખે છે; ખાલી ઇનપુટ માટે એક શૂન્ય બાઇટ લખે છે
- `decode_txt`: સળંગ અક્ષર-સેગમેન્ટ વાંચે છે અને તેમને વિનાનુકૂળતા સાથે ફરી જોડીને બાઇટ એરે બનાવે છે

### સ્થિરાંકો અને પ્રકારો

- પ્રોટોકોલ સ્થિરાંકો: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` તથા મેસેજ હેડર ફ્લેગ `FLAG_*`
- એન્યુમ પ્રકારો: `QType`, `RCode`, `RData`, `Error`
- સ્ટ્રક્ચર: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
