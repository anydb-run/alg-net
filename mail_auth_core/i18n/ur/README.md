# mail_auth_core

ایک مکمل طور پر IO سے پاک ای میل تصدیقی بنیادی فنکشنز کی لائبریری، جس میں DKIM، SPF اسٹیپ اسٹیٹ مشین اور DMARC پالیسی تشریح و ہم آہنگی شامل ہے؛ ریگولر ایکسپریشنز اور serde پر انحصار نہیں کرتی۔

## بنیادی صلاحیتیں

- DKIM کلیدیں اور دستخط: RSA-2048-SHA256 اور Ed25519-SHA256 دونوں کی حمایت؛ RSA نجی کلید کو مختصر شکل میں 256 بائٹس کے بڑے آخری نمبر `p || q` کے طور پر انکوڈ کیا جا سکتا ہے اور دونوں سمتوں میں بغیر نقصان کے بحال کیا جا سکتا ہے
- DKIM معیاری سازی اور دستخط کی تصدیق: صفر ریگولر ایکسپریشنز کے ساتھ دستخط ہیڈر کی تشریح، `relaxed` اور `simple` ہیڈر-باڈی معیاری سازی، فولڈ شدہ ہیڈرز کی بحالی، نیچے سے اوپر کی جانب دوبارہ ظاہر ہونے والے ہیڈرز کا انتخاب، اور TXT / خام پبلک کی بائٹس کی تصدیق کی حمایت
- SPF اسٹیپ اسٹیٹ مشین: IO کے بغیر `v=spf1` میکانزم اور ماڈیفائرز کی قدر کا اجرا، زیادہ سے زیادہ 10 DNS میکانزم کویریز اور زیادہ سے زیادہ 2 خالی کویریز پر سختی سے عمل کرتے ہوئے فیوز کی منظوری
- DMARC پالیسی تشریح اور ہم آہنگی: `p`، `sp`، `adkim`، `aspf`، `pct`، `rua`، `ruf` ٹیگز کی تشریح، سخت اور نرم تنظیمی ڈومین ہم آہنگی کی حمایت، نیز کسٹم تنظیمی ڈومین اخذ کرنے والے فنکشنز کی سہولت
- ضروریات کے مطابق فیچرز کا انتخاب: بطور ڈیفالٹ `send` + `verify` کی حمایت، نیز الگ الگ صرف `send` یا `verify` فعال کرنے کی سہولت

## استعمال کی نمائش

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

  // 1. RSA-2048 کا مختصر (p, q) اخذ و بحالی اور DKIM دستخط تصدیق کا مکمل چکر
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 دستخط تصدیق کا مکمل چکر
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF کا IO سے آزاد اسٹیپ اسٹیٹ مشین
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

  // 4. DMARC پالیسی تشریح اور ہم آہنگی کا تعین
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
