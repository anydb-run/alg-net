# mail_auth_core

पूर्ण IO-रहित ईमेल प्रमाणीकरण मूल-कार्य-समूह ग्रंथालय; DKIM, SPF पायरी-आधारित अवस्था-यंत्र आणि DMARC धोरण-विश्लेषण व जुळणी यांचा समावेश. नियम-अभिव्यक्ती आणि serde वर अवलंबून नाही.

## मुख्य क्षमता

- DKIM की आणि स्वाक्षरी: RSA-2048-SHA256 व Ed25519-SHA256 समर्थित; RSA खाजगी की स्थिर 256 बाइट्सच्या बिग-एंडियन मूळसंख्या `p || q` या रूपात संक्षिप्त कोड करता येते व द्विदिशीय नुकसान-रहित पुनर्स्थापना शक्य
- DKIM कॅनॅनिकलायझेशन व स्वाक्षरी-तपासणी: शून्य-नियम-अभिव्यक्तीने स्वाक्षरी-हेडर विश्लेषण; `relaxed` व `simple` हेडर-शरीर कॅनॅनिकलायझेशन, वळलेले हेडर पुनर्स्थापना, तळापासून वरच्या दिशेने समान-नाव हेडर निवड आणि TXT / मूळ सार्वजनिक-की बाइट्सने स्वाक्षरी-तपासणी समर्थित
- SPF पायरी-आधारित अवस्था-यंत्र: IO-रहित `v=spf1` यंत्रणा व संशोधक मूल्यनिर्धारण; कमाल 10 DNS यंत्रणा-क्वेरी व कमाल 2 रिक्त-क्वेरी सुरक्षा-प्रतिबंध कडकपणे पाळले जाते
- DMARC धोरण-विश्लेषण व जुळणी: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` टॅग विश्लेषण; कडक व शिथिल संस्थात्मक-डोमेन जुळणी व कस्टम संस्थात्मक-डोमेन काढण्याची फलन समर्थित
- वैशिष्ट्य आवश्यकतेनुसार कापणी: डिफॉल्ट `send` + `verify` समर्थित; केवळ `send` किंवा `verify` स्वतंत्रपणे सक्रिय करता येते

## वापराचे प्रात्यक्षिक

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

  // 1. RSA-2048 संक्षिप्त (p, q) एक्सपोर्ट-पुनर्स्थापन व DKIM स्वाक्षरी-तपासणी प्रवाह
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 स्वाक्षरी-तपासणी प्रवाह
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO-रहित पायरी-आधारित अवस्था-यंत्र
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

  // 4. DMARC धोरण-विश्लेषण व जुळणी निष्कर्ष
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
