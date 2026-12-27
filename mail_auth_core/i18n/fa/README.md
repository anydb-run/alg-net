# mail_auth_core

کتابخانه‌ای کاملاً بدون ورودی/خروجی برای عملیات اولیهٔ تأیید ایمیل، شامل DKIM، ماشین حالت گام‌به‌گام SPF و تحلیل و تطبیق سیاست DMARC، بدون وابستگی به عبارت‌های منظم و serde.

## قابلیت‌های اصلی

- کلیدها و امضاهای DKIM: از RSA-2048-SHA256 و Ed25519-SHA256 پشتیبانی می‌کند؛ کلید خصوصی RSA را می‌توان به‌صورت فشرده در قالب عدد اول بزرگ‌اندازهٔ ثابت 256 بایتی `p || q` کدگذاری کرد و به‌صورت دوسویه و بدون از دست رفتن داده بازیابی نمود
- نرمال‌سازی و تأیید امضای DKIM: تجزیهٔ سر امضا بدون عبارت منظم، با پشتیبانی از نرمال‌سازی سر و بدنهٔ `relaxed` و `simple`، بازگرداندن سرهای خط‌شکن، انتخاب سرهای هم‌نام از پایین به بالا و تأیید امضا با TXT یا بایت‌های کلید عمومی خام
- ماشین حالت گام‌به‌گام SPF: اجرای سازوکار `v=spf1` و ارزیابی تغییرکننده‌ها بدون ورودی/خروجی، با رعایت دقیق حداکثر ۱۰ جست‌وجوی مکانیزم DNS و حداکثر ۲ جست‌وجوی خالی به‌عنوان قطع‌کنندهٔ مدار
- تحلیل و تطبیق سیاست DMARC: تجزیهٔ برچسب‌های `p`، `sp`، `adkim`، `aspf`، `pct`، `rua` و `ruf`، با پشتیبانی از تطبیق دامنهٔ سازمانی دقیق و شل و تابع سفارشی استخراج دامنهٔ سازمانی
- برش ویژگی‌ها بر اساس نیاز: پشتیبانی از حالت پیش‌فرض `send` + `verify` و امکان فعال‌سازی جداگانهٔ `send` یا `verify`

## نمونهٔ استفاده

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

  // 1. استخراج و بازیابی فشردهٔ (p, q) برای RSA-2048 و گردش کامل امضا و تأیید DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. گردش کامل امضا و تأیید Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. ماشین حالت گام‌به‌گام SPF بدون ورودی/خروجی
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

  // 4. تحلیل سیاست DMARC و تعیین تطبیق
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
