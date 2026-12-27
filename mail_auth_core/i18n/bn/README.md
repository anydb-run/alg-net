# mail_auth_core

সম্পূর্ণ IO-বিরহিত ইমেইল প্রমাণীকরণ প্রাইমিটিভ লাইব্রেরি; DKIM, SPF স্টেপিং স্টেট মেশিন ও DMARC নীতি বিশ্লেষণ-সমন্বয় নির্বাহ করে, নিয়মতান্ত্রিক নিয়ম (regex) এবং serde-এর উপর নির্ভর করে না।

## মূল ক্ষমতা

- DKIM চাবি ও স্বাক্ষর: RSA-2048-SHA256 ও Ed25519-SHA256 সমর্থিত; RSA গোপন চাবি নির্দিষ্ট 256 বাইট big-endian মৌলিক সংখ্যা `p || q` হিসেবে সংকীর্ণভাবে এনকোড করা যায় এবং দ্বিমুখীভাবে হারাহীনভাবে পুনরুদ্ধার করা যায়
- DKIM নর্মালাইজেশন ও স্বাক্ষর প্রমাণীকরণ: শূন্য regex-ভিত্তিক সই হেড বিশ্লেষণ; `relaxed` ও `simple` হেড-বডি নর্মালাইজেশন, ভাঁজ-করা হেড পুনরুদ্ধার, নিচ-থেকে-উপর সমনাম হেড নির্বাচন এবং TXT / মূল পাবলিক চাবি বাইট স্বাক্ষর প্রমাণীকরণ সমর্থিত
- SPF স্টেপিং স্টেট মেশিন: IO-বিরহীন ড্রাইভে `v=spf1` মেকানিজম ও মডিফায়ার মূল্যায়ন; সর্বোচ্চ 10টি DNS মেকানিজম কুয়েরি ও সর্বোচ্চ 2টি খালি কুয়েরি ফিউজের কঠোর প্রয়োগ
- DMARC নীতি বিশ্লেষণ ও সমন্বয়: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` ট্যাগ বিশ্লেষণ; কঠোর ও ঢিলা সংগঠন-ডোমেইন সমন্বয় ও কাস্টম সংগঠন-ডোমেইন নিষ্কাশন ফাংশন সমর্থিত
- ফিচার চাহিদা অনুযায়ী ট্রিমিং: ডিফল্ট `send` + `verify` সমর্থিত; `send` অথবা `verify` আলাদাভাবেও চালু করা যায়

## ব্যবহার প্রদর্শন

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

  // 1. RSA-2048 সংকীর্ণ (p, q) এক্সপোর্ট/পুনরুদ্ধার ও DKIM সই/প্রমাণীকরণ রাউন্ডট্রিপ
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 সই/প্রমাণীকরণ রাউন্ডট্রিপ
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO-বিরহিত স্টেপিং স্টেট মেশিন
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

  // 4. DMARC নীতি বিশ্লেষণ ও সমন্বয় নির্ণয়
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
