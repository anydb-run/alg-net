# mime_stream

ตัววิเคราะห์ RFC 5322 และ MIME แบบสตรีมผ่านเดียว ตัวสร้างข้อความ และสถานะแมชชีนความโปร่งใสจุด SMTP.

ออกแบบสำหรับกระบวนการรับอีเมล จัดทำดัชนี และส่งมอบ โดยไม่ใช้เรกูลาร์เอ็กซ์เพรสชัน รองรับถอดรหัสคำที่เข้ารหัส วิเคราะห์สตรีมตามขอบเขตไบต์ใดก็ได้ ระบุตำแหน่งออฟเซ็ตดั้งเดิมของไฟล์แนป ป้องกันการแทรกส่วนหัว และการเพิ่มจุดคู่/กำจัดจุดซ้ำ.

## คุณสมบัติ

- สถานะแมชชีนจำกัดแบบสตรีมผ่านเดียว รองรับการป้อนข้อมูลเป็นชิ้นส่วนไบต์ใดก็ได้ ให้ผลลัพธ์ที่สอดคล้องกับการวิเคราะห์แพ็กเกจเต็ม
- ดึงข้อมูลฟิลด์ซองจดหมาย นับจำนวนรอบรับ และสร้างบทสรุปแบบข้อความธรรมดา โดยบทสรุปจะถูกตัดให้สั้นลงอย่างปลอดภัยตามขอบเขตอักขระ UTF-8
- บันทึกช่วงเริ่มต้นและสิ้นสุดของไฟล์แนป `multipart` หลายระดับในสตรีมไบต์ดั้งเดิมอย่างแม่นยำ โดยไม่เก็บเนื้อหาไฟล์แนปไว้ในแคช
- บล็อกอย่างเข้มงวดกรณีส่วนหัวเดี่ยวยาวเกินไป เกินขีดจำกัดไบต์รวมของส่วนหัว และซ้อนกันลึกเกินไป
- ถอดรหัสคำที่เข้ารหัสตาม RFC 2047 โดยไม่ใช้เรกูลาร์เอ็กซ์เพรสชัน รองรับ Base64, Quoted-Printable และการรวมช่องว่างระหว่างคำที่ติดกัน
- ตัวสร้างข้อความ RFC 5322 ที่เป็นไปตามมาตรฐาน พร้อมบล็อกการแทรก CRLF ในชื่อส่วนหัวและค่าส่วนหัว
- สถานะแมชชีนการเพิ่มจุดคู่และกำจัดจุดซ้ำตาม SMTP RFC 5321 โดยไม่มีการจัดสรรหน่วยความจำ คืนค่าจำนวนไบต์ที่ประมวลผลไปแล้วอย่างแม่นยำ

## ตัวอย่างการใช้งาน

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // สร้างข้อความ RFC 5322 ที่เป็นไปตามมาตรฐาน
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // ป้อนข้อมูลให้ตัววิเคราะห์เป็นสตรีมทีละน้อย
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // ถอดรหัสคำที่เข้ารหัสตาม RFC 2047 แยกต่างหาก
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // เพิ่มจุดคู่และกำจัดจุดซ้ำสำหรับ SMTP แบบไป-กลับ
  let mut stuffed = Vec::new();
  let mut stuffer = DotStuffer::new();
  stuffer.push(&raw, &mut stuffed);
  stuffer.finish(&mut stuffed);

  let mut restored = Vec::new();
  let mut unstuffer = DotUnstuffer::new();
  let step = unstuffer.push(&stuffed, &mut restored)?;
  assert_eq!(
    step,
    DotStep::Done {
      consumed: stuffed.len()
    }
  );
  assert_eq!(restored, raw);
  println!("dot_roundtrip_len={}", restored.len());
  Ok(())
}
```

## คำอธิบายอินเทอร์เฟซ

- `ParserCfg`: การกำหนดค่าขีดจำกัดสำหรับการวิเคราะห์แบบสตรีม ประกอบด้วย `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` และ `max_snippet_byte`
- `MimeParser`: สถานะแมชชีนสำหรับการวิเคราะห์แบบสตรีม มีเมธอด `new`, `feed` และ `finish`
- `ParsedMail`: ผลลัพธ์การวิเคราะห์ ประกอบด้วย `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` และ `attachment_li`
- `AttachmentMeta`: เมทาดาตาของไฟล์แนป ประกอบด้วย `part_idx`, `file_name`, `content_type`, `disposition`, `offset` และ `len`
- `decode_rfc2047`: ถอดรหัสคำที่เข้ารหัส RFC 2047 แบบไม่ใช้ regex รองรับการแปลง UTF-8, ASCII และ ISO-8859-1 อย่างปลอดภัย
- `MailBuilder`: ตัวสร้างข้อความ RFC 5322 รองรับ `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` และ `finish`
- `DotStuffer`: สถานะเครื่องเติมจุดคู่ใน SMTP ให้ `new`, `push`, `finish`
- `DotUnstuffer`: สถานะเครื่องกำจัดจุดซ้ำใน SMTP ให้ `new`, `push` และคืนค่า `DotStep` ชี้ว่าเสร็จสิ้นหรือยังพร้อมจำนวนไบต์ที่ประมวลผลแล้ว
- `Error`: enum ของความผิดพลาด ครอบคลุม `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` และ `InvalidDotStream`
