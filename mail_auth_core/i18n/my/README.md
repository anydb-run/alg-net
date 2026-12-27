# mail_auth_core

IO မပါသော email authentication primitive library ဖြစ်ပြီး DKIM၊ SPF step state machine နှင့် DMARC policy parsing alignment တို့ကိုအပေါင်းပါဝင်၊ regex နှင့် serde မသုံးပါ။

## အဓိက Features

- DKIM key နှင့် signing: RSA-2048-SHA256 နှင့် Ed25519-SHA256 ကို support ပြီး၊ RSA private key ကို fixed 256-byte big-endian primes `p || q` အဖြစ် compact encode လုပ်၍ lossless bidirectional recovery လုပ်နိုင်
- DKIM normalization နှင့် signature verification: regex မသုံးဘဲ signature header ကို zero-regex parse လုပ်ပြီး၊ `relaxed` နှင့် `simple` header/body normalization၊ folded header unfolding၊ bottom-up duplicate header selection နှင့် TXT / raw public key bytes ဖြင့် signature verification တို့ကို support
- SPF step state machine: IO မပါဘဲ `v=spf1` mechanism နှင့် modifier evaluation ကို drive လုပ်ပြီး၊ DNS mechanism query အများဆုံး 10 နှင့် empty query အများဆုံး 2 ကို strictly enforce
- DMARC policy parsing နှင့် alignment: `p`၊ `sp`၊ `adkim`၊ `aspf`၊ `pct`၊ `rua`၊ `ruf` tag တွေကို parse လုပ်ပြီး၊ strict နှင့် relaxed organization domain alignment နှင့် custom organization domain extraction function တို့ကို support
- Features ကို need-based trim လုပ်နိုင်: default `send` + `verify` ကို support ပြီး၊ `send` သက်သက် သို့မဟုတ် `verify` သက်သက် ကိုတစ်ခုတည်း enable လုပ်လည်းရ

## အသုံးပြုမှု Demo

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

  // 1. RSA-2048 compact (p, q) export/recovery နှင့် DKIM sign/verify roundtrip
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 sign/verify roundtrip
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO မသုံးသော step state machine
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

  // 4. DMARC policy parsing နှင့် alignment determination
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
