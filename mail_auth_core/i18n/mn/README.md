# mail_auth_core

Цэвэр IO-гүй имэйл баталгаажуулалтын анхдагч сан бөгөөд DKIM, SPF-ийн алхмын төлөвийн автомат болон DMARC-ын бодлогын задлал, нийцлийг хамарна. Регуляр илэрхийлэл ба serde-ээс хамаарахгүй.

## Гол боломжууд

- DKIM түлхүүр болон гарын үсэг: RSA-2048-SHA256 ба Ed25519-SHA256-ыг дэмжинэ. RSA-ийн нууц түлхүүрийг тогтмол 256 байтын их эцэстэй гүрвэлжсэн `p || q` хэлбэрээр нягт кодлож, хоёр чиглэлээр алдаагүйгээр сэргээх боломжтой
- DKIM стандартчилал болон баталгаажуулалт: Регуляр илэрхийлэлгүйгээр гарын үсгийн толгойг задлан, `relaxed` болон `simple` толгой-биеийн стандартчилал, хураагдсан толгойн сэргээлт, доороос дээш давтагдсан толгойг сонгох, TXT / анхны нийтийн түлхүүрийн байтаар баталгаажуулах боломжийг дэмжинэ
- SPF-ийн алхмын төлөвийн автомат: IO-гүйгээр `v=spf1` механизмыг жолоодож, модификаторуудыг тооцоолно. DNS механизмын хамгийн их 10 удаагийн хайлт болон хамгийн их 2 удаагийн хоосон хайлтын хязгаарыг хатуу мөрдөнө
- DMARC-ын бодлогын задлал болон нийцэл: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` шошгуудыг задлан, хатуу болон сул байгууллагын домэйн нийцэл мөн байгууллагын домэйн гарган авахын хувьд тусгаар тохируулсан функцийг дэмжинэ
- Шинж чанарыг хэрэгцээнд тохируулан хасах: Өгөгдмөл `send` + `verify`-г дэмжихээс гадна `send` эсвэл `verify`-г тус тусад нь идэвхжүүлж болно

## Хэрэглээний жишээ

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

  // 1. RSA-2048-ийн нягт (p, q) гаргалгаа, сэргээлт болон DKIM-ийн гарын үсэг баталгаажуулалтын бүрэн мөчлөг
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519-ийн гарын үсэг баталгаажуулалтын бүрэн мөчлөг
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF-ийн IO-гүй алхмын төлөвийн автомат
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

  // 4. DMARC-ын бодлогын задлал болон нийцлийн тодорхойлолт
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
