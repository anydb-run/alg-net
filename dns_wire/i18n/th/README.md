# การเข้ารหัสและถอดรหัสรูปแบบสายของแพ็กเก็ต DNS

ไลบรารีเข้ารหัสและถอดรหัสแพ็กเก็ต DNS สำหรับสภาพแวดล้อม `no_std` ซึ่งขึ้นอยู่กับ `alloc` และไม่ขึ้นอยู่กับ `serde` และนิพจน์ปกติ รองรับส่วนหัว ข้อคำถาม รีคอร์ดทรัพยากร การบีบอัดชื่อโดเมน การแบ่งส่วนข้อความที่ยาวเกินไป และเฟรมที่มีคำนำหน้าความยาว TCP พร้อมทั้งจำกัดจำนวนการกระโดดและทิศทางของตัวชี้การบีบอัดอย่างเข้มงวดในขั้นตอนการถอดรหัส

## คุณสมบัติ

- รองรับ `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` และประเภทที่ไม่ทราบ `Raw` อย่างสมบูรณ์
- การเข้ารหัสชื่อโดเมนใช้ตารางบีบอัดแบบสแต็กขนาดคงที่ในตัว ไม่จำเป็นต้องใช้ตารางแฮชบนฮีป และปิดการใช้งานการบีบอัดสำหรับชื่อโดเมนเป้าหมายของ `SRV` ตาม RFC 2782
- การถอดรหัสชื่อโดเมนบังคับให้ตัวชี้การบีบอัดชี้กลับไปข้างหน้าอย่างเคร่งครัด ปฏิเสธการกระโดดไปข้างหน้า การอ้างอิงตัวเอง วงจร จำนวนการกระโดดที่เกินขีดจำกัด แท็กที่ยาวเกินไป และชื่อเต็มที่ยาวเกินไป
- `TXT` ที่ยาวเกินไปจะถูกแบ่งและเข้ารหัสโดยอัตโนมัติตามขีดจำกัดสูงสุดของแต่ละส่วนตัวอักษร และเมื่อถอดรหัสจะถูกเชื่อมต่อกลับอย่างไม่สูญเสียข้อมูล ซึ่งรองรับรีคอร์ดประเภทกุญแจสาธารณะ RSA-2048 โดยตรง
- `encode_with_limit` เมื่อเกินขีดจำกัดจะย้อนกลับรีคอร์ดที่ยังไม่สมบูรณ์โดยอัตโนมัติ ตั้งค่าแฟล็ก `TC` และอัปเดตจำนวนของแต่ละส่วน
- มี `reverse_owner_key` สำหรับคีย์ตัวพิมพ์เล็กแบบกลับด้าน และ `normalize_name` สำหรับฟังก์ชันปรับให้เป็นมาตรฐาน เพื่ออำนวยความสะดวกในการจัดเก็บคีย์-ค่าแบบเรียงลำดับและการย้อนกลับไปใช้คำนำหน้าแบบ wildcard
- มี `hinfo_rfc8482` สำหรับช่วยสร้าง และการเข้ารหัส/ถอดรหัสเฟรมที่มีคำนำหน้าความยาว TCP

## การใช้งาน

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // การปรับชื่อโดเมนให้เป็นมาตรฐานและการสร้างคีย์แบบกลับด้าน
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // การสร้างส่วนหัวของข้อความตอบกลับ
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // การเข้ารหัส TXT ที่ยาวเกินไปโดยแบ่งส่วนอัตโนมัติ พร้อม HINFO ตาม RFC 8482 และ EDNS0 OPT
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

  // การเข้ารหัส/ถอดรหัสและการห่อหุ้มด้วยเฟรม TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // การจำกัดความยาวแพ็กเก็ตและตั้งค่า TC โดยอัตโนมัติ
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## คำอธิบายอินเทอร์เฟซ

### แพ็กเก็ตและเฟรม

- `Message::encode`: เข้ารหัสแพ็กเก็ต DNS ทั้งหมดและคืนค่าอาร์เรย์ไบต์
- `Message::encode_with_limit`: เข้ารหัสตามขีดจำกัดไบต์ เมื่อเกินขีดจำกัดจะย้อนกลับรีคอร์ดปัจจุบัน ตั้งค่า `TC` และตัดรีคอร์ดถัดๆ ไปทิ้ง
- `Message::decode`: ตรวจสอบความยาว ความปลอดภัยของตัวชี้ ขอบเขตของแต่ละรีคอร์ด และไบต์ส่วนเกิน แล้วถอดรหัสเป็น `Message`
- `encode_tcp_frame`: เพิ่มคำนำหน้าความยาวแบบ big-endian ขนาดสองไบต์ และปฏิเสธแพ็กเก็ตว่างและแพ็กเก็ตที่ยาวเกินไป
- `decode_tcp_frame_len`: อ่านคำนำหน้าความยาวแบบ big-endian ขนาดสองไบต์ และปฏิเสธคำนำหน้าที่ถูกตัดขาดและแพ็กเก็ตที่มีความยาวเป็นศูนย์
- `hinfo_rfc8482`: สร้างข้อมูลของรีคอร์ด `HINFO` โดยมี `CPU` เป็น `RFC8482` และ `OS` ว่างเปล่า

### ชื่อโดเมนและข้อความ

- `normalize_name`: ตรวจสอบความยาวของแท็กและชื่อเต็ม ลบจุดสุดท้ายเพียงจุดเดียวออก และแปลงเป็นตัวพิมพ์เล็ก ASCII สำหรับโดเมนรากจะคืนค่าสตริงว่าง
- `reverse_owner_key`: ส่งออกไบต์ตัวพิมพ์เล็ก ASCII ของแท็กในลำดับย้อนกลับ โดยคั่นด้วย `\0` และลงท้ายด้วย `\0` สำหรับโดเมนรากจะคืนค่าอาร์เรย์ไบต์ว่าง
- `encode_txt`: แบ่งไบต์สไลซ์ที่มีความยาวเท่าใดก็ได้เป็นส่วนตัวักษรที่มีคำนำหน้าความยาวหลายส่วนและเขียนลงในบัฟเฟอร์ หากไม่มีข้อมูลเข้าจะเขียนไบต์ศูนย์หนึ่งไบต์
- `decode_txt`: อ่านส่วนตัวอักษรที่ต่อเนื่องกันและเชื่อมต่อกลับเป็นอาร์เรย์ไบต์อย่างไม่สูญเสียข้อมูล

### ค่าคงที่และประเภทข้อมูล

- ค่าคงที่ของโปรโตคอล: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` และแฟล็กในส่วนหัว `FLAG_*`
- ประเภท Enum: `QType`, `RCode`, `RData`, `Error`
- โครงสร้าง: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
