# mail_auth_core

IO-ರಹಿತ ಇಮೇಲ್ ಪ್ರಮಾಣೀಕರಣ ಮೂಲಪುಸ್ತಕ; DKIM, SPF ಹಂತಿತ ಸ್ಥಿತಿ ಯಂತ್ರ ಮತ್ತು DMARC ನೀತಿ ವಿಶ್ಲೇಷಣೆ-ಹೊಂದಾಣಿಕೆಯನ್ನು ಒಳಗೊಂಡಿದ್ದು, ರೆಗ್ಯುಲರ್ ಎಕ್ಸ್‌ಪ್ರೆಷನ್‌ಗಳು ಅಥವಾ serde ಅನ್ನು ಅವಲಂಬಿಸುವುದಿಲ್ಲ.

## ಮುಖ್ಯ ಸಾಮರ್ಥ್ಯಗಳು

- DKIM ಕೀಲಿ ಮತ್ತು ಸಹಿ: RSA-2048-SHA256 ಹಾಗೂ Ed25519-SHA256 ಅನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ; RSA ಖಾಸಗಿ ಕೀಲಿಯನ್ನು ನಿಶ್ಚಿತ 256 ಬೈಟ್‌ಗಳ ದೊಡ್ಡ-ಅಂತ್ಯದ ಅವಿಭಾಜ್ಯ ಸಂಖ್ಯೆಗಳಾದ `p || q` ಆಗಿ ಸಂಕುಚಿತವಾಗಿ ಎನ್‌ಕೋಡ್ ಮಾಡಿ, ಎರಡೂ ದಿಕ್ಕುಗಳಲ್ಲಿ ಯಾವುದೇ ನಷ್ಟವಿಲ್ಲದೆ ಪುನರ್ಸ್ಥಾಪಿಸಬಹುದು
- DKIM ಮಾನಕೀಕರಣ ಮತ್ತು ಸಹಿ ಪರಿಶೀಲನೆ: ಯಾವುದೇ ರೆಗ್ಯುಲರ್ ಎಕ್ಸ್‌ಪ್ರೆಷನ್ ಬಳಸದೆ ಸಹಿ ಹೆಡರ್ ಅನ್ನು ವಿಶ್ಲೇಷಿಸುತ್ತದೆ; `relaxed` ಮತ್ತು `simple` ಹೆಡರ್-ದೇಹ ಮಾನಕೀಕರಣ, ಫೋಲ್ಡ್ ಮಾಡಿದ ಹೆಡರ್‌ಗಳ ಪುನರ್ಸ್ಥಾಪನೆ, ಕೆಳಗಿನಿಂದ ಮೇಲಕ್ಕೆ ಪುನರಾವರ್ತಿತ ಹೆಡರ್ ಆಯ್ಕೆ ಹಾಗೂ TXT / ಮೂಲ ಸಾರ್ವಜನಿಕ ಕೀಲಿ ಬೈಟ್‌ಗಳ ಸಹಿ ಪರಿಶೀಲನೆಯನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ
- SPF ಹಂತಿತ ಸ್ಥಿತಿ ಯಂತ್ರ: IO-ರಹಿತವಾಗಿ `v=spf1` ಯಂತ್ರಾಂಗಗಳು ಮತ್ತು ಮಾಡಿಫೈಯರ್‌ಗಳ ಮೌಲ್ಯನಿರ್ಣಯವನ್ನು ಚಾಲಿಸುತ್ತದೆ; ಗರಿಷ್ಠ 10 DNS ಯಂತ್ರಾಂಗ ಕ್ವೆರಿಗಳು ಮತ್ತು ಗರಿಷ್ಠ 2 ಖಾಲಿ ಕ್ವೆರಿಗಳ ಸೀಮೆಯನ್ನು ಕಟ್ಟುನಿಟ್ಟಾಗಿ ಜಾರಿಗೊಳಿಸುತ್ತದೆ
- DMARC ನೀತಿ ವಿಶ್ಲೇಷಣೆ ಮತ್ತು ಹೊಂದಾಣಿಕೆ: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` ಟ್ಯಾಗ್‌ಗಳನ್ನು ವಿಶ್ಲೇಷಿಸುತ್ತದೆ; ಕಟ್ಟುನಿಟ್ಟು ಮತ್ತು ಸಡಿಲ ಸಂಸ್ಥಾಪನಾ ಡೊಮೇನ್ ಹೊಂದಾಣಿಕೆಗಳ ಜೊತೆಗೆ ಕಸ್ಟಮ್ ಸಂಸ್ಥಾಪನಾ ಡೊಮೇನ್ ವ್ಯುತ್ಪಾದನಾ ಕಾರ್ಯಗಳನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ
- ಅಗತ್ಯಾನುಸಾರ ವೈಶಿಷ್ಟ್ಯಗಳ ಕಡಿತ: ಡೀಫಾಲ್ಟ್ ಆಗಿ `send` + `verify` ಅನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ; ಅಥವಾ `send` ಅಥವಾ `verify` ಅನ್ನು ಪ್ರತ್ಯೇಕವಾಗಿ ಸಕ್ರಿಯಗೊಳಿಸಬಹುದು

## ಬಳಕೆ ಪ್ರದರ್ಶನ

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

  // 1. RSA-2048 ಸಂಕುಚಿತ (p, q) ರಫ್ತು-ಪುನರ್ಸ್ಥಾಪನೆ ಮತ್ತು DKIM ಸಹಿ-ಪರಿಶೀಲನೆಯ ಪೂರ್ಣ ಚಕ್ರ
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 ಸಹಿ-ಪರಿಶೀಲನೆಯ ಪೂರ್ಣ ಚಕ್ರ
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO-ರಹಿತ ಹಂತಿತ ಸ್ಥಿತಿ ಯಂತ್ರ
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

  // 4. DMARC ನೀತಿ ವಿಶ್ಲೇಷಣೆ ಮತ್ತು ಹೊಂದಾಣಿಕೆ ನಿರ್ಣಯ
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
