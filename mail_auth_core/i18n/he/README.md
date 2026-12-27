# mail_auth_core

ספריית פרימיטיבים לאימות דוא"ל, ללא I/O, המכסה DKIM, מכונת מצבים מדורגת ל-SPF וניתוח מיוגן DMARC עם התאמה, ללא תלות בהבעות רגולריות וב-serde

## יכולות עיקריות

- מפתחות וחותמות DKIM: תמיכה ב-RSA-2048-SHA256 וב-Ed25519-SHA256; מפתח פרטי RSA ניתן לקידוד קומפקטי כ-256 בתים קבועים של ראשוניים בסדר גודל גדול `p || q` עם שחזור דו-כיווני ללא אובדן
- קנוניזציה ווידוא חותמת DKIM: ניתוח כותרת החתימה ללא רגולריות; תמיכה בקנוניזציה של כותרות וגוף בסגנון `relaxed` ו-`simple`, שחזור כותרות מקופלות, בחירה מקצה תחתון של כותרות שמתחרות ווידוא חותמה ב-TXT / בתים של מפתח ציבורי גולמי
- מכונת מצבים מדורגת ל-SPF: עיבוד ללא I/O של מנגנונים ומשני `v=spf1`; אכיפה מחמירה של עד 10 שאילתות מנגנון DNS ועד 2 מנגנוני נזף בשאילתות ריקות
- ניתוח מיוגן DMARC והתאמה: ניתוח תגיות `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`; תמיכה בהתאמת דומיין ארגוני במצב מחמיר ובמצב רופף, ופונקציית חילוץ דומיין ארגוני מותאמת
- חיתוך יכולות לפי דרישה: תמיכה כברירת מחדל ב-`send` + `verify`; ניתן להפעיל `send` או `verify` בנפרד

## הדגמת שימוש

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

  // 1. ייצוא ושחזור קומפקטי של (p, q) ב-RSA-2048 וחלון חתימה/וידוא DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. חלון חתימה/וידוא Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. מכונת מצבים מדורגת ל-SPF ללא I/O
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

  // 4. ניתוח מיוגן DMARC וקביעת התאמה
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
