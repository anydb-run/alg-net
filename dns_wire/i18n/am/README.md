# የDNS ማልኪያ ላይን ቅርጸት ኢንኮዲንግና ዲኮዲንግ

`no_std` አካባቢ ለሆነ የDNS ማልኪያ ኢንኮዲንግና ዲኮዲንግ ላይብረሪ፤ `alloc` ላይ የሚመረኮዝ ሲሆን `serde` እና ሬጉላር ኤክስፕረሽን አይጠቀምም። የመልእክት ራስ፣ የጥያቄ ክፍል፣ የሀብት ሪከርድ፣ የዶሜይን ስም ጫና፣ ከረጅም ጽሑፍ ክፍሎች እና የTCP ርዝመት ቅድመ-ጥገና ፍሬሞችን ይሸፍናል፤ በዲኮዲንግ ደረጃም የጫና ፖይንተር ዝላይ ብዛትና አቅጣጫን በጥብቅ ይገድባል።

## ባህሪያት

- `A`፣ `AAAA`፣ `NS`፣ `CNAME`፣ `PTR`፣ `MX`፣ `TXT`፣ `SOA`፣ `SRV`፣ `TLSA`፣ `CAA`፣ `HINFO`፣ `OPT` እና የማይታወቅ ዓይነት `Raw` ሙሉ በሙሉ ይደግፋል።
- የዶሜይን ስም ኢንኮዲንግ ውስጥ የተዋሃደ ቋሚ ስታክ አቅሙ የጫና ሰንጠረዥ አለ፤ በሂፕ ላይ የሃሽ ሰንጠረዥ አያስፈልግም፣ እንዲሁም በRFC 2782 መሠረት ለ`SRV` የዒላማ ዶሜይን ስም ጫናን ይከለክላል።
- የዶሜይን ስም ዲኮዲንግ የጫና ፖይንተርን በጥብቅ ወደ ፊት እንዲያመለክት ያስገድዳል፤ ወደ ኋላ ዝላይ፣ ራስን ማጠቃቀም፣ ዑደት፣ ከገደብ በላይ ዝላይ፣ ከረጅም ምልክት እና ከረጅም ሙሉ ስም ይገድባል።
- ከረጅም `TXT` በራሱ በጽሑፍ ክፍል ገደብ መሠረት ይከፋፈላል፤ በዲኮዲንግ ጊዜ ያለ ጉዳት ይገጣጠማል፣ እንዲሁም የRSA-2048 ንጽፅፍ ዘገባ ሲያባረክ ሪከርዶችን በቀጥታ ይደግፋል።
- `encode_with_limit` ከገደብ በላይ ሲሆን ያልተሟላውን ሪከርድ በራሱ ይመልሳል፣ `TC` ምልክትን ያቀምሳል እና የእያንዳንዱን ክፍል ቁጥር ያዘምናል።
- `reverse_owner_key` የተገለበጠ ትናንሽ ፊደላት ቁልፍን እና `normalize_name` መደናገጥ ፈንክሽንን ያቀርባል፤ ይህም በቅደም ተከተል ለሚቀመጡ ቁልፍ-እሴት ማከማቻዎች እና ለዋይልድካርድ ቅድመ-ጥገና ዝላይ ይረዳል።
- `hinfo_rfc8482` ለመገንባት የሚረዳ ፈንክሽን እና የTCP ርዝመት ቅድመ-ጥገና ፍሬም ኢንኮዲንግና ዲኮዲንግን ይሰጣል።

## አጠቃቀም

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // የዶሜይን ስምን መደናገጥ እና የተገለበጠ ቁልፍ መፍጠር
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // የምላሽ መልእክት ራስን መገንባት
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // ከረጅም TXT በራሱ በክፍሎች መኮድ፣ ከRFC 8482 HINFO እና EDNS0 OPT ጋር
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

  // ኢንኮዲንግና ዲኮዲንግ እና የTCP ፍሬም ማሸግ
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // የማልኪያውን ርዝመት መገደብ እና `TC`ን በራሱ መቀመጥ
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## የመሳሪያ መግለጫ

### ማልኪያዎችና ፍሬሞች

- `Message::encode`፦ ሙሉ የDNS ማልኪያን በኢንኮድ አድርጎ የባይት ስብስብ ይመልሳል።
- `Message::encode_with_limit`፦ በባይት ገደብ መሠረት ይኮዳል፤ ከገደቡ በላይ ሲሆን የአሁኑን ሪከርድ ይመልሳል፣ `TC`ን ያቀምሳል እና ቀጣዮቹን ሪከርዶች ይቁረጣል።
- `Message::decode`፦ ርዝመትን፣ የፖይንተር ደኅንነትን፣ የእያንዳንዱን ሪከርድ ወሰን እና ተጨማሪ ባይቶችን ካረጋገጠ በኋላ ወደ `Message` ይደኮዳል።
- `encode_tcp_frame`፦ ሁለት-ባይት ትልቅ-ወደ-ጎን የርዝመት ቅድመ-ጥገና ይጨምራል፤ ባዶ ማልኪያን እና ከረጅም ማልኪያን ይገድባል።
- `decode_tcp_frame_len`፦ ሁለት-ባይት ትልቅ-ወደ-ጎን የርዝመት ቅድመ-ጥገናን ያንብባል፤ የተቆረጠ ቅድመ-ጥገናን እና ዜሮ ርዝመትን ይገድባል።
- `hinfo_rfc8482`፦ `CPU` `RFC8482` እና `OS` ባዶ የሆነ የ`HINFO` ሪከርድ ጭነት ይገነባል።

### ዶሜይን ስሞችና ጽሑፎች

- `normalize_name`፦ የምልክትና የሙሉ ስም ርዝመትን ያረጋግጣል፣ አንድን የመጨረሻ ነጥብ ያስወግዳል፣ ወደ ASCII ትናንሽ ፊደላት ይለውጣል፤ የሥር ዶሜይን ስም ደግሞ ባዶ ስትሪንግ ይመልሳል።
- `reverse_owner_key`፦ በምልክት ቅደም ተከተል የተገለበጡ ASCII ትናንሽ ፊደላትን ባይቶች ያፈጸማል፣ በ`\0` ይለያያል እና በ`\0` ያጠናቅቃል፤ የሥር ዶሜይን ስም ደግሞ ባዶ የባይት ስብስብ ይመልሳል።
- `encode_txt`፦ ማንኛውንም ርዝመት ያለውን የባይት ቁርጥራጭ በርዝመት ቅድመ-ጥገና ያላቸው ባለብዙ ጽሑፍ ክፍሎች ይከፋፈላል እና በቦፍረር ውስጥ ይጽፋል፤ ባዶ ግብዓት ደግሞ አንድ ዜሮ ባይት ይጽፋል።
- `decode_txt`፦ ተከታታይ የጽሑፍ ክፍሎችን ያንብባል እና ያለ ጉዳት ወደ የባይት ስብስብ ይገጣጠማል።

### ቋሚዎችና ዓይነቶች

- የፕሮቶኮል ቋሚዎች፦ `HEADER_LEN`፣ `EDNS_UDP_MAX`፣ `MAX_LABEL_LEN`፣ `MAX_NAME_LEN`፣ `MAX_PTR_JUMP`፣ `CLASS_IN` እና የመልእክት ራስ ምልክቶች `FLAG_*`።
- የኢንሙት ዓይነቶች፦ `QType`፣ `RCode`፣ `RData`፣ `Error`።
- መዋቅሮች፦ `Header`፣ `Question`፣ `ResourceRecord`፣ `EdnsOpt`፣ `Message`።
