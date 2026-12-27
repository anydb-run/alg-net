# ការក្រុះបំភ្នែក រចនាបន្ទាត់ខ្សែ ក្រាប DNS

ប្រព័ន្ធ ក្រុះបំភ្នែក ក្រាប DNS សម្រាប់ បរិបទ `no_std` ដែល ពឹងផ្អែក លើ `alloc` ប៉ុន្តែ មិន ពឹងផ្អែក លើ `serde` ក្នុល រូបវិធីអក្សរ ទេ។ គ្របដណ្តប់ ក្បាលក្រាប ផ្នែកសំណួរ កំណត់ធនធាន ការប្រមូល ឈ្មោះដតសតំបន់ ការចែកប្លង់ អត្ថបទវែងលើស ក្នុល ក្រឡាជាមុខប្រវែង TCP ហើយ នៅ ដំណាក់កាល បំភ្នែក កំណត់រឹងមាំ ចំនួនលោត ក្នុល ទិស កណ្តុរប្រមូល។

## លក្ខណៈពិសេស

- គាំទ្រពេញលេញ `A`、`AAAA`、`NS`、`CNAME`、`PTR`、`MX`、`TXT`、`SOA`、`SRV`、`TLSA`、`CAA`、`HINFO`、`OPT` ក្នុល ប្រភេទមិនរំលឹក `Raw`
- ការក្រុះឈ្មោះដតសតំបន់ មានតារាងប្រមូលដែលបង្កាន់មូលដ្ឋានក្នុងកំណត់ទំហំបណ្ណថេរ មិនចាំបាច់តារាងហាសក្នុងដឺរ ហើយ តាម RFC 2782 បានហាមប្រមូលឈ្មោះដតសតំបន់គោលដៅ `SRV`
- ការបំភ្នែកឈ្មោះដតសតំបន់ បង្ខិតកណ្តុរប្រមូលត្រូវបង្កត់ទៅខាងមុខយ៉ាងតឹងរ៉ឹង បដិសេធលោតមុន សំដង់ខ្លួនវា វដ្ត លោតលើសកំណត់ ប៉ែងវែងលើស ក្នុល ឈ្មោះពេញវែងលើស
- `TXT` វែងលើសត្រូវបានក្រុះដោយចែកប្លង់តាមកំណត់ចំនួនអក្សរដោយខ្លួនវា ហើយ នៅពេលបំភ្នែកត្រូវបានភ្ជាប់ឡើងវិញដោយមិនបាត់បង់ គាំទ្រការសរសេរកំណត់ប្រភេទគន្លឹះបំបែក RSA-2048 បានដោយផ្ទាល់
- `encode_with_limit` នៅពេលលោតកំណត់ធម្មតា កំណត់ដែលមិនទាន់រួចរាល់ត្រូវបានត្រឡប់ខ្លួនវាដោយខ្លួនវា កំណត់សញ្ញា `TC` ហើយ ធ្វើបច្ចុប្បន្នភាពការរាប់ចំនួននីមួយៗផ្នែក
- ផ្តល់ `reverse_owner_key` សម្រាប់បង្កើតគន្លឹះអក្សរតូចតាមលំដាប់ច្បាស់ ក្នុល `normalize_name` អនុប្បវិទ្យធ្វើឲ្យពិតត្រឹមត្រូវ ដើម្បីរក្សាទុកគន្លឹះ-តម្លៃតាមលំដាប់ ក្នុល ការត្រឡប់ខ្លួនវាតាមមុខដើមអក្សរជំនួស
- ផ្តល់ `hinfo_rfc8482` សម្រាប់បង្កើតជំនួយ ក្នុល ការក្រុះបំភ្នែកក្រឡាជាមុខប្រវែង TCP

## របៀបប្រើ

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // ការធ្វើឲ្យឈ្មោះដតសតំបន់ពិតត្រឹមត្រូវ និងការបង្កើតគន្លឹះតាមលំដាប់ច្បាស់
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // បង្កើតក្បាលក្រាបឆ្លើយ
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // TXT វែងលើសក្រុះដោយចែកប្លង់តាមខ្លួនវា រួមជាមួយ RFC 8482 HINFO និង EDNS0 OPT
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

  // ការក្រុះបំភ្នែក និងការវេនក្រឡា TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // កំណត់ប្រវែងក្រាប និងកំណត់សញ្ញា TC ដោយខ្លួនវា
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## ការពន្យល់មុខប្រើ

### ក្រាប និង ក្រឡា

- `Message::encode`៖ ក្រុះក្រាប DNS ពេញលេញ ហើយ ត្រឡប់ទំព័របៃត
- `Message::encode_with_limit`៖ ក្រុះតាមកំណត់ឥតិឥតិបៃត នៅពេលលោតកំណត់ កំណត់បច្ចុប្បន្នត្រូវបានត្រឡប់ កំណត់សញ្ញា `TC` ហើយ កាត់ប្រមូលកំណត់ក្រោយមក
- `Message::decode`៖ បញ្ជាក់ប្រវែង ភាពមានសុវត្ថិភាពកណ្តុរ រង្វាស់នីមួយៗ ក្នុល បៃតតាមខាងក្រោយ រួច បំភ្នែកជា `Message`
- `encode_tcp_frame`៖ បន្ថែមជាមុខប្រវែងពីរបៃតតាមលំដាប់ម៉ាសធំ បដិសេធខ្រាបទទេ ក្នុល ក្រាបវែងលើស
- `decode_tcp_frame_len`៖ អានជាមុខប្រវែងពីរបៃតតាមលំដាប់ម៉ាសធំ បដិសេធកាមុខដែលត្រូវបានកាត់ប្រមូល ហើយ ប្រវែងសូន្យ
- `hinfo_rfc8482`៖ បង្កើតផ្នែកព័ត៌មាន `HINFO` ដែល `CPU` គឺជា `RFC8482` ហើយ `OS` ទទេ

### ឈ្មោះដតសតំបន់ និង អត្ថបទ

- `normalize_name`៖ បញ្ជាក់ប្រវែងប៉ែង និង ឈ្មោះពេញ ដាច់ចំណុចខាងក្រោយមួយ ហើយ ប្តូរទៅ ASCII អក្សរតូច ឈ្មោះដតសតំបន់ដើម ត្រឡប់ខ្ញែមទទេ
- `reverse_owner_key`៖ បញ្ចេញបៃត ASCII អក្សរតូចតាមលំដាប់ច្បាស់ប៉ែង បែងចែក និង បញ្ចប់ដោយ `\0` ឈ្មោះដតសតំបន់ដើម ត្រឡប់ទំព័របៃតទទេ
- `encode_txt`៖ ចែកប្លង់ផ្នែកបៃតប្រវែងណាមួយជាប៉ែងអក្សរជាមុខប្រវែងច្រើន ហើយ សរសេរទៅទីកន្លែងផ្ទុកទិន្នន័យ បញ្ចូលទទេ សរសេរបៃតសូន្យមួយ
- `decode_txt`៖ អានប៉ែងអក្សរតាមលំដាប់ ហើយ ភ្ជាប់ឡើងវិញដោយមិនបាត់បង់ ជាទំព័របៃត

### តម្លៃថេរ និង ប្រភេទ

- តម្លៃថេរប្រព័ន្ធ៖ `HEADER_LEN`、`EDNS_UDP_MAX`、`MAX_LABEL_LEN`、`MAX_NAME_LEN`、`MAX_PTR_JUMP`、`CLASS_IN` ក្នុល សញ្ញាក្បាលក្រាប `FLAG_*`
- ប្រភេទរាយបញ្ជី៖ `QType`、`RCode`、`RData`、`Error`
- រចនាបាល៖ `Header`、`Question`、`ResourceRecord`、`EdnsOpt`、`Message`
