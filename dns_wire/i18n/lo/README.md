# ການເຂົ້າລະຫັດ ແລະ ຖອດລະຫັດຮູບແບບສາຍຂອງຂໍ້ຄວາມ DNS

ຫ້ອງສະໝຸດເຂົ້າລະຫັດ ແລະ ຖອດລະຫັດຂໍ້ຄວາມ DNS ສຳລັບສະພາບແວດລ້ອມ `no_std`, ອີງໃສ່ `alloc`, ບໍ່ອີງໃສ່ `serde` ແລະ ສຳນວນປົກກະຕິ. ຄອບຄຸມສ່ວນຫົວຂອງຂໍ້ຄວາມ, ສ່ວນຄຳຖາມ, ບັນທຶກຊັບພະຍາກອນ, ການບີບອັດຊື່ໂດເມນ, ການແບ່ງຂໍ້ຄວາມທີ່ຍາວເກີນ ແລະ ເຟຣມນຳໜ້າຄວາມຍາວແບບ TCP, ແລະ ໃນໄລຍະຖອດລະຫັດ ຈຳກັດຢ່າງເຂັ້ມງວດຈຳນວນການກະໂດດ ແລະ ທິດທາງຂອງຕົວຊີ້ການບີບອັດ.

## ຄຸນລັກສະນະ

- ຮອງຮັບຢ່າງຄົບຖ້ວນ `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` ແລະປະເພດທີ່ບໍ່ຮູ້ຈັກ `Raw`
- ການເຂົ້າລະຫັດຊື່ໂດເມນມີຕາຕະລາງບີບອັດຄວາມຈຸສະແທັກຄົງທີ່ໃນຕົວ, ບໍ່ຈຳເປັນຕ້ອງມີຕາຕະລາງແຮຊໃນກອງ (heap), ແລະປິດການບີບອັດສຳລັບຊື່ໂດເມນເປົ້າໝາຍ `SRV` ຕາມ RFC 2782
- ການຖອດລະຫັດຊື່ໂດເມນບັງຄັບໃຫ້ຕົວຊີ້ການບີບອັດຊີ້ກັບໄປຂ້າງໜ້າຢ່າງເຄັ່ງຄັດ, ປະຕິເສດການກະໂດດໄປຂ້າງໜ້າ, ການອ້າງອີງຕົນເອງ, ວົງຈອນ, ຈຳນວນການກະໂດດເກີນຂີດຈຳກັດ, ປ້າຍທີ່ຍາວເກີນ ແລະ ຊື່ເຕັມທີ່ຍາວເກີນ
- `TXT` ທີ່ຍາວເກີນຈະຖືກແບ່ງອັດຕະໂນມັດຕາມຂອບເຂດສູງສຸດຂອງແຕ່ລະສ່ວນອັກຂະຫຼະເພື່ອເຂົ້າລະຫັດ, ເມື່ອຖອດລະຫັດຈະຖືກເຊື່ອມຕໍ່ກັນໂດຍບໍ່ສູນເສຍຂໍ້ມູນ, ຮອງຮັບບັນທຶກປະເພດກຸນແຈສາທາລະນະ RSA-2048 ໄດ້ໂດຍກົງ
- `encode_with_limit` ເມື່ອເກີນຂອບເຂດຈະຍ້ອນກັບບັນທຶກທີ່ຍັງບໍ່ສົມບູນອັດຕະໂນມັດ, ຕັ້ງຄ່າແຟລັກ `TC` ແລະ ປັບປຸງຕົວນັບຂອງແຕ່ລະສ່ວນ
- ມີ `reverse_owner_key` ສຳລັບຄີກົງກັນຂ້າມແບບໂຕພິມນ້ອຍ ແລະ `normalize_name` ສຳລັບປັບຊື່ໃຫ້ເປັນຮູບແບບມາດຕະຖານ, ເພື່ອສະດວກໃນການເກັບຄ່າຄີແບບຈັດລຽງ ແລະ ການຖອຍກັບດ້ວຍຄຳນຳໜ້າແບບວິລະະນາມ
- ມີ `hinfo_rfc8482` ຊ່ວຍສ້າງ ແລະ ການເຂົ້າ/ຖອດລະຫັດເຟຣມທີ່ມີຄ່າຄວາມຍາວ TCP ນຳໜ້າ

## ການນຳໃຊ້

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // ການປັບຊື່ໂດເມນໃຫ້ເປັນມາດຕະຖານ ແລະ ການສ້າງຄີກົງກັນຂ້າມ
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // ການສ້າງຫົວຂໍ້ຂອງຂໍ້ຄວາມຕອບກັບ
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // ການເຂົ້າລະຫັດ TXT ທີ່ຍາວເກີນໂດຍແບ່ງເປັນສ່ວນອັດຕະໂນມັດ, ພ້ອມກັບ RFC 8482 HINFO ແລະ EDNS0 OPT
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

  // ການເຂົ້າ/ຖອດລະຫັດ ແລະ ການຫໍ່ເຟຣມ TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // ຈຳກັດຄວາມຍາວຂອງຂໍ້ຄວາມ ແລະ ຕັ້ງຄ່າ TC ອັດຕະໂນມັດ
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## ຄຳອະທິບາຍອິນເຕີເຟດ

### ຂໍ້ຄວາມ ແລະ ເຟຣມ

- `Message::encode`: ເຂົ້າລະຫັດຂໍ້ຄວາມ DNS ທີ່ສົມບູນ ແລະ ສົ່ງຄືນເປັນອາເຣໄບຕ໌
- `Message::encode_with_limit`: ເຂົ້າລະຫັດຕາມຂອບເຂດສູງສຸດຂອງໄບຕ໌, ເມື່ອເກີນຂອບເຂດຈະຍ້ອນກັບບັນທຶກປັດຈຸບັນ, ຕັ້ງຄ່າ `TC` ແລະ ຕັດບັນທຶກຕໍ່ໄປອອກ
- `Message::decode`: ກວດສອບຄວາມຍາວ, ຄວາມປອດໄພຂອງຕົວຊີ້, ຂອບເຂດຂອງແຕ່ລະບັນທຶກ ແລະ ໄບຕ໌ທີ່ຕິດຕາມ, ແລ້ວຖອດລະຫັດເປັນ `Message`
- `encode_tcp_frame`: ເພີ່ມຄ່າຄວາມຍາວແບບ big-endian ຂະໜາດສອງໄບຕ໌ນຳໜ້າ, ປະຕິເສດຂໍ້ຄວາມທີ່ວ່າງເປົ່າ ແລະ ຂໍ້ຄວາມທີ່ຍາວເກີນ
- `decode_tcp_frame_len`: ອ່ານຄ່າຄວາມຍາວແບບ big-endian ຂະໜາດສອງໄບຕ໌ນຳໜ້າ, ປະຕິເສດຄ່ານຳໜ້າທີ່ຖືກຕັດ ແລະ ຄວາມຍາວເປັນສູນ
- `hinfo_rfc8482`: ສ້າງຂໍ້ມູນບັນທຶກ `HINFO` ໂດຍໃຫ້ `CPU` ເປັນ `RFC8482` ແລະ `OS` ເປັນຄ່າວ່າງ

### ໂດເມນ ແລະ ຂໍ້ຄວາມ

- `normalize_name`: ກວດສອບຄວາມຍາວຂອງແຕ່ລະປ້າຍຊື່ ແລະ ຊື່ເຕັມ, ລຶບຈຸດທ້າຍພຽງຈຸດດຽວອອກ ແລະ ປ່ຽນເປັນໂຕພິມນ້ອຍ ASCII, ໂດເມນຮາກຈະສົ່ງຄືນເປັນສາຍວ່າງ
- `reverse_owner_key`: ສົ່ງອອກໄບຕ໌ໂຕພິມນ້ອຍ ASCII ໂດຍຈັດລຽງປ້າຍຊື່ກົງກັນຂ້າມ ແລະ ແຍກດ້ວຍ `\0` ພ້ອມທັງລົງທ້າຍດ້ວຍ `\0`, ໂດເມນຮາກຈະສົ່ງຄືນເປັນອາເຣໄບຕ໌ວ່າງ
- `encode_txt`: ແບ່ງສ່ວນໄບຕ໌ທີ່ມີຄວາມຍາວເທົ່າໃດກໍໄດ້ເປັນຫຼາຍສ່ວນອັກຂະຫຼະທີ່ມີຄ່າຄວາມຍາວນຳໜ້າ ແລະ ຂຽນລົງໃນບັບເຟີ, ຖ້າຂໍ້ມູນເຂົ້າວ່າງຈະຂຽນໄບຕ໌ສູນໜຶ່ງໂຕ
- `decode_txt`: ອ່ານສ່ວນອັກຂະຫຼະທີ່ຕໍ່ເນື່ອງກັນ ແລະ ເຊື່ອມຕໍ່ກັນໂດຍບໍ່ສູນເສຍຂໍ້ມູນເປັນອາເຣໄບຕ໌

### ຄ່າຄົງທີ່ ແລະ ປະເພດຂໍ້ມູນ

- ຄ່າຄົງທີ່ຂອງໂປຣໂຕຄອນ: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` ແລະ ແຟລັກຂອງຫົວຂໍ້ຂໍ້ຄວາມ `FLAG_*`
- ປະເພດອີນັມ: `QType`, `RCode`, `RData`, `Error`
- ໂຄງສ້າງ: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
