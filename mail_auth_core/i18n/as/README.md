# mail_auth_core

সম্পূৰ্ণ IO-বিহীন ইমেইল প্ৰমাণীকৰণ প্ৰাইমিটিভ লাইব্ৰেৰী, DKIM, SPF স্টেপিং স্টেট মেচিন আৰু DMARC নীতি বিশ্লেষণ-সংৰেখন অন্তৰ্ভুক্ত; ৰেগুলাৰ এক্সপ্ৰেছন বা serde-ৰ ওপৰত কোনো নিৰ্ভৰশীলতা নাই।

## মূল সামৰ্থ্যসমূহ

- DKIM কী আৰু স্বাক্ষৰ: RSA-2048-SHA256 আৰু Ed25519-SHA256 সমৰ্থন কৰে; RSA ব্যক্তিগত কীক স্থিৰ 256 বাইটৰ বৃহৎ-অৱস্থানীয় মৌলিক সংখ্যা `p || q` হিচাপে সংকুচিতভাৱে এনক'ড কৰিব পাৰি আৰু দুয়োদিশে কোনো ক্ষতি নোহোৱাকৈ পুনৰুদ্ধাৰ কৰিব পাৰি।
- DKIM কেননিকেলাইজেচন আৰু স্বাক্ষৰ যাচনী: শূন্য ৰেগুলাৰ এক্সপ্ৰেছনেৰে স্বাক্ষৰ হেডাৰ বিশ্লেষণ কৰে; `relaxed` আৰু `simple` হেডাৰ-বডি কেননিকেলাইজেচন, ফোল্ড কৰা হেডাৰ পুনৰুদ্ধাৰ, তলৰ পৰা ওপৰলৈ পুনৰাবৃত্ত হেডাৰ নিৰ্বাচন, আৰু TXT / মূল পাব্লিক-কী বাইটৰ স্বাক্ষৰ যাচনী সমৰ্থন কৰে।
- SPF স্টেপিং স্টেট মেচিন: IO-বিহীনভাৱে `v=spf1` মেকানিজম আৰু মডিফায়াৰ মূল্যায়ন চলায়; সৰ্বাধিক 10টা DNS মেকানিজম কুৱেৰী আৰু সৰ্বাধিক 2টা শূন্য কুৱেৰীৰ ফায়াৰ-আউট কঠোৰভাৱে প্ৰয়োগ কৰে।
- DMARC নীতি বিশ্লেষণ আৰু সংৰেখন: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` টেগ বিশ্লেষণ কৰে; কঠোৰ আৰু শিথিল সাংগঠনিক ড'মেইন সংৰেখন, লগতে কাষ্টম সাংগঠনিক ড'মেইন নিষ্কাশন ফাংচন সমৰ্থন কৰে।
- প্ৰয়োজন অনুসৰি বৈশিষ্ট্য কাটিং: ডিফ'ল্ট `send` + `verify` সমৰ্থন কৰে; পৃথকে `send` বা `verify` সক্ৰিয় কৰিব পাৰি।

## ব্যৱহাৰৰ উদাহৰণ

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

  // 1. RSA-2048 সংকুচিত (p, q) ৰপ্তানি-পুনৰুদ্ধাৰ আৰু DKIM স্বাক্ষৰ-যাচনীৰ ৰাউণ্ডট্ৰিপ
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 স্বাক্ষৰ-যাচনীৰ ৰাউণ্ডট্ৰিপ
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO-বিহীন স্টেপিং স্টেট মেচিন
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

  // 4. DMARC নীতি বিশ্লেষণ আৰু সংৰেখন নিৰ্ণয়
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
