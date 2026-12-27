# mail_auth_core

ਬਿਨਾਂ ਕਿਸੇ IO ਵਾਲੀ ਈਮੇਲ ਪ੍ਰਮਾਣੀਕਰਨ ਪ੍ਰਾਈਮਿਟਿਵ ਲਾਇਬ੍ਰੇਰੀ, ਜਿਸ ਵਿੱਚ DKIM, SPF ਸਟੈਪਡ ਸਟੇਟ ਮਸ਼ੀਨ ਅਤੇ DMARC ਪਾਲਿਸੀ ਪਾਰਸਿੰਗ ਤੇ ਅਲਾਈਨਮੈਂਟ ਸ਼ਾਮਲ ਹਨ; ਰੈਗੂਲਰ ਐਕਸਪ੍ਰੈਸ਼ਨਾਂ ਅਤੇ serde 'ਤੇ ਨਿਰਭਰ ਨਹੀਂ।

## ਮੁੱਖ ਸਮਰੱਥਾਵਾਂ

- DKIM ਕੁੰਜੀਆਂ ਅਤੇ ਦਸਤਖ਼ਤ: RSA-2048-SHA256 ਅਤੇ Ed25519-SHA256 ਦਾ ਸਮਰਥਨ; RSA ਨਿੱਜੀ ਕੁੰਜੀ ਨੂੰ ਸਥਿਰ 256-ਬਾਈਟ ਬਿਗ-ਐਂਡੀਅਨ ਅਭਾਜਿਅ `p || q` ਵਜੋਂ ਸੰਕੁਚਿਤ ਢੰਗ ਨਾਲ ਐਨਕੋਡ ਕੀਤਾ ਜਾ ਸਕਦਾ ਹੈ ਅਤੇ ਦੋਵੇਂ ਦਿਸ਼ਾਵਾਂ ਵਿੱਚ ਬਿਨਾਂ ਨੁਕਸਾਨ ਦੇ ਮੁੜ ਬਹਾਲ ਕੀਤਾ ਜਾ ਸਕਦਾ ਹੈ
- DKIM ਕੈਨੋਨਿਕਲਾਈਜ਼ੇਸ਼ਨ ਅਤੇ ਦਸਤਖ਼ਤ ਜਾਂਚ: ਬਿਨਾਂ ਕਿਸੇ ਰੈਗੂਲਰ ਐਕਸਪ੍ਰੈਸ਼ਨ ਦੇ ਦਸਤਖ਼ਤ ਹੈਡਰ ਪਾਰਸ ਕਰਦਾ ਹੈ; `relaxed` ਅਤੇ `simple` ਹੈਡਰ-ਬਾਡੀ ਕੈਨੋਨਿਕਲਾਈਜ਼ੇਸ਼ਨ, ਫੋਲਡ ਕੀਤੇ ਹੈਡਰਾਂ ਦੀ ਮੁੜ-ਬਹਾਲੀ, ਹੇਠੋਂ ਉੱਪਰ ਵੱਲ ਦੁਹਰਾਏ ਗਏ ਹੈਡਰਾਂ ਦੀ ਚੋਣ ਅਤੇ TXT / ਮੂਲ ਪਬਲਿਕ-ਕੀ ਬਾਈਟਾਂ 'ਤੇ ਦਸਤਖ਼ਤ ਜਾਂਚ ਦਾ ਸਮਰਥਨ ਕਰਦਾ ਹੈ
- SPF ਸਟੈਪਡ ਸਟੇਟ ਮਸ਼ੀਨ: ਬਿਨਾਂ IO ਦੇ `v=spf1` ਮਕੈਨਿਜ਼ਮ ਅਤੇ ਮੋਡੀਫਾਇਰ ਮੁੱਲਾਂਕਣ ਨੂੰ ਚਲਾਉਂਦੀ ਹੈ; ਵੱਧ ਤੋਂ ਵੱਧ 10 DNS ਮਕੈਨਿਜ਼ਮ ਕਵੇਰੀਆਂ ਅਤੇ ਵੱਧ ਤੋਂ ਵੱਧ 2 ਖਾਲੀ ਕਵੇਰੀਆਂ 'ਤੇ ਫਾਇਰ-ਆਊਟ ਨਿਯਮਾਂ ਦੀ ਸਖ਼ਤੀ ਨਾਲ ਪਾਲਣਾ ਕਰਦੀ ਹੈ
- DMARC ਪਾਲਿਸੀ ਪਾਰਸਿੰਗ ਅਤੇ ਅਲਾਈਨਮੈਂਟ: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` ਅਤੇ `ruf` ਟੈਗਾਂ ਨੂੰ ਪਾਰਸ ਕਰਦਾ ਹੈ; ਸਟ੍ਰਿਕਟ ਅਤੇ ਲੂਜ਼ ਆਰਗੇਨਾਈਜ਼ੇਸ਼ਨ-ਡੋਮੇਨ ਅਲਾਈਨਮੈਂਟ ਦੇ ਨਾਲ-ਨਾਲ ਕਸਟਮ ਆਰਗੇਨਾਈਜ਼ੇਸ਼ਨ-ਡੋਮੇਨ ਐਕਸਟ੍ਰੈਕਸ਼ਨ ਫੰਕਸ਼ਨਾਂ ਦਾ ਸਮਰਥਨ ਕਰਦਾ ਹੈ
- ਜ਼ਰੂਰਤ ਅਨੁਸਾਰ ਫੀਚਰ ਕਟੌਤੀ: ਡਿਫਾਲਟ ਤੌਰ 'ਤੇ `send` + `verify` ਦਾ ਸਮਰਥਨ; `send` ਜਾਂ `verify` ਵਿੱਚੋਂ ਕਿਸੇ ਇੱਕ ਨੂੰ ਵੱਖਰੇ ਤੌਰ 'ਤੇ ਵੀ ਚਾਲੂ ਕੀਤਾ ਜਾ ਸਕਦਾ ਹੈ

## ਵਰਤੋਂ ਦਾ ਪ੍ਰਦਰਸ਼ਨ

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

  // 1. RSA-2048 ਦੇ ਸੰਕੁਚਿਤ (p, q) ਐਕਸਪੋਰਟ/ਮੁੜ-ਬਹਾਲੀ ਅਤੇ DKIM ਦਸਤਖ਼ਤ-ਜਾਂਚ ਦਾ ਰਾਊਂਡਟ੍ਰਿਪ
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 ਦਸਤਖ਼ਤ-ਜਾਂਚ ਦਾ ਰਾਊਂਡਟ੍ਰਿਪ
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF ਬਿਨਾਂ IO ਵਾਲੀ ਸਟੈਪਡ ਸਟੇਟ ਮਸ਼ੀਨ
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

  // 4. DMARC ਪਾਲਿਸੀ ਪਾਰਸਿੰਗ ਅਤੇ ਅਲਾਈਨਮੈਂਟ ਨਿਰਧਾਰਣ
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
