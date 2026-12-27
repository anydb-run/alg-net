# mail_auth_core

مكتبة أولية لمصادقة البريد الإلكتروني خالية تمامًا من عمليات الإدخال/الإخراج، تغطي DKIM وآلة الحالة المتدرجة لـ SPF وتحليل ومواءمة سياسات DMARC، دون الاعتماد على التعبيرات النمطية أو serde.

## القدرات الأساسية

- مفاتيح وتوقيعات DKIM: تدعم RSA-2048-SHA256 وEd25519-SHA256، ويمكن ترميز مفتاح RSA الخاص بشكل مدمج في أرقام أولية big-endian ثابتة بحجم 256 بايت على هيئة `p || q` مع إمكانية استعادته بالكامل في كلا الاتجاهين دون فقد.
- توحيد DKIM والتحقق من التوقيعات: تحليل رؤوس التوقيع دون أي تعبيرات نمطية، وتدعم توحيد الرأس والمحتوى بنمطي `relaxed` و`simple`، واستعادة الرؤوس الملتوية، واختيار الرؤوس المتكررة من الأسفل إلى الأعلى، والتحقق من التوقيعات باستخدام TXT أو بايتات المفتاح العام الخام.
- آلة الحالة المتدرجة لـ SPF: تشغيل آلية `v=spf1` وتقييم المعدِّلات دون أي عمليات إدخال/إخراج، مع التطبيق الصارم لحد أقصى 10 استعلامات DNS للآليات وحد أقصى استعلامين فارغين قبل قطع التنفيذ.
- تحليل سياسات DMARC والمواءمة: تحلل الوسوم `p` و`sp` و`adkim` و`aspf` و`pct` و`rua` و`ruf`، وتدعم مواءمة نطاق المؤسسة بالنمطين الصارم والمرن، بالإضافة إلى دالة مخصصة لاستخراج نطاق المؤسسة.
- تخصيص الميزات حسب الحاجة: الوضع الافتراضي يدعم `send` + `verify`، ويمكن تمكين `send` أو `verify` بشكل منفصل.

## عرض توضيحي للاستخدام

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

  // 1. تصدير واستعادة (p, q) المدمج لـ RSA-2048 وإتمام دورة توقيع والتحقق من DKIM ذهابًا وإيابًا
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. دورة توقيع والتحقق من Ed25519 ذهابًا وإيابًا
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. آلة الحالة المتدرجة لـ SPF دون أي عمليات إدخال/إخراج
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

  // 4. تحليل سياسات DMARC وتحديد نتيجة المواءمة
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
