# mail_auth_core

पूर्णतः IO-रहित ईमेल प्रमाणीकरण प्रिमिटिव लाइब्रेरी, जिसमें DKIM, SPF स्टेप-स्टेट मशीन और DMARC नीति विश्लेषण व संरेखन शामिल हैं; नियमित अभिव्यक्ति और serde पर निर्भर नहीं।

## मुख्य क्षमताएँ

- DKIM कुंजियाँ और हस्ताक्षर: RSA-2048-SHA256 और Ed25519-SHA256 का समर्थन; RSA निजी कुंजी को सघन रूप से 256-बाइट निश्चित बिग-एंडियन अभाज्य `p || q` के रूप में एन्कोड किया जा सकता है और द्विदिशीय रूप से बिना हानि के पुनर्स्थापित किया जा सकता है
- DKIM कैनोनिकलाइज़ेशन और हस्ताक्षर सत्यापन: शून्य नियमित-अभिव्यक्ति से हस्ताक्षर हेडर का विश्लेषण; `relaxed` और `simple` हेडर-बॉडी कैनोनिकलाइज़ेशन, फोल्डेड हेडर पुनर्स्थापना, नीचे-से-ऊपर समान-नाम हेडर चयन, तथा TXT / मूल पब्लिक-की बाइट्स से हस्ताक्षर सत्यापन का समर्थन
- SPF स्टेप-स्टेट मशीन: IO-रहित रूप से `v=spf1` तंत्र और संशोधक का मूल्यांकन; अधिकतम 10 DNS तंत्र-पूछताछ और अधिकतम 2 खाली-पूछताछ पर रोक के नियमों का कड़ाई से पालन
- DMARC नीति विश्लेषण और संरेखन: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` टैग का विश्लेषण; सख्त और शिथिल संगठन-डोमेन संरेखन तथा कस्टम संगठन-डोमेन निष्कर्षण फ़ंक्शन का समर्थन
- लक्षणों की आवश्यकता अनुसार छँटाई: डिफ़ॉल्ट रूप से `send` + `verify` का समर्थन; `send` या `verify` को अलग-अलग भी सक्षम किया जा सकता है

## उपयोग का प्रदर्शन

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

  // 1. RSA-2048 सघन (p, q) निर्यात-पुनर्स्थापन और DKIM हस्ताक्षर-सत्यापन राउंडट्रिप
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 हस्ताक्षर-सत्यापन राउंडट्रिप
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO-रहित स्टेप-स्टेट मशीन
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

  // 4. DMARC नीति विश्लेषण और संरेखन निर्धारण
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
