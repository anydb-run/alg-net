# mail_auth_core

ไลบรารีพื้นฐานสำหรับการยืนยันอีเมลแบบไร้ IO โดยสมบูรณ์ ครอบคลุมสเตตแมชชีนแบบขั้นตอนของ DKIM, SPF และการวิเคราะห์จัดเรียงนโยบาย DMARC โดยไม่พึ่งพาเรกูลาร์เอ็กซ์เพรสชันและ serde

## ความสามารถหลัก

- DKIM คีย์และลายเซ็น: รองรับ RSA-2048-SHA256 และ Ed25519-SHA256 คีย์ส่วนตัว RSA สามารถเข้ารหัสแบบกระชับเป็นจำนวนเฉพาะ big-endian ขนาดคงที่ 256 ไบต์ `p || q` และกู้คืนกลับได้อย่างไม่สูญเสียข้อมูลทั้งสองทิศทาง
- การทำให้เป็นมาตรฐานและการตรวจสอบลายเซ็น DKIM: วิเคราะห์ส่วนหัวลายเซ็นแบบ zero-regex รองรับการทำให้ส่วนหัวและเนื้อหาเป็นมาตรฐานแบบ `relaxed` และ `simple` การกู้คืนส่วนหัวที่พับ (folded header) การเลือกส่วนหัวชื่อซ้ำจากล่างขึ้นบน และการตรวจสอบลายเซ็นด้วย TXT / ไบต์คีย์สาธารณะดิบ
- สเตตแมชชีนแบบขั้นตอนของ SPF: ขับเคลื่อนกลไก `v=spf1` และการประเมินตัวปรับแต่งแบบไร้ IO บังคับใช้การค้นหา DNS กลไกไม่เกิน 10 ครั้ง และการตัดวงจรจากการค้นหาว่างไม่เกิน 2 ครั้ง
- การวิเคราะห์และการจัดเรียงนโยบาย DMARC: วิเคราะห์แท็ก `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` รองรับการจัดเรียงโดเมนองค์กรแบบเข้มงวดและแบบผ่อนปรน รวมถึงฟังก์ชันดึงโดเมนองค์กรแบบกำหนดเอง
- การตัดทอนฟีเจอร์ตามความต้องการ: รองรับค่าเริ่มต้น `send` + `verify` หรือเปิดใช้งานเฉพาะ `send` หรือ `verify` แยกกันได้

## ตัวอย่างการใช้งาน

```rust
use std::net::{IpAddr, Ipv4Addr};

use mail_auth_core::{
  DkimKey, DkimSigner, DmarcPolicy, RsaKeyPair, SpfDnsAnswer, SpfEval, SpfQueryKind, SpfStep,
  ed25519_from_seed, rsa_pq_from_bytes, rsa_pq_to_bytes, verify_dkim_msg,
};

fn run() -> mail_auth_core::Result<()> {
  let raw_msg = b"From: alice@mail.example.com\r\n\
To: bob@example.org\r\n\
Subject: Hello\r\n\
\r\n\
Plain message body.  \r\n\r\n";

  // 1. การส่งออกและกู้คืน (p, q) แบบกระชับของ RSA-2048 พร้อมการลงลายเซ็นและตรวจสอบ DKIM ไป-กลับ
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. การลงลายเซ็นและตรวจสอบ Ed25519 ไป-กลับ
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. สเตตแมชชีนแบบขั้นตอนของ SPF แบบไร้ IO
  let client_ip = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 12));
  let mut spf = SpfEval::new(client_ip, "example.com");
  let spf_outcome = loop {
    match spf.step() {
      SpfStep::NeedDns { qtype, name } => {
        let answer = match (qtype, name.as_str()) {
          (SpfQueryKind::Txt, "example.com") => {
            SpfDnsAnswer::Txt(vec!["v=spf1 ip4:198.51.100.0/24 -all".to_owned()])
          }
          _ => SpfDnsAnswer::NotFound,
        };
        spf.feed_dns(answer);
      }
      SpfStep::Done(outcome) => break outcome,
    }
  };
  println!("SPF outcome: {spf_outcome:?}");

  // 4. การวิเคราะห์นโยบาย DMARC และการตัดสินการจัดเรียง
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
