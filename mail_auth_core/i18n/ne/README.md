# mail_auth_core

IO-रहित मेल प्रमाणीकरण प्रिमिटिभ लाइब्रेरी, DKIM, SPF स्टेप्ड स्टेट मेसिन र DMARC नीति विश्लेषण-संरेखण समावेश; रेगुलर एक्सप्रेसन र serde मा निर्भरता छैन।

## मुख्य क्षमताहरू

- DKIM कुञ्जी र हस्ताक्षर: RSA-2048-SHA256 र Ed25519-SHA256 समर्थन; RSA निजी कुञ्जीलाई निश्चित 256-बाइट बिग-एन्डियन अभाज्य सङ्ख्या `p || q` मा सङ्कुचित एन्कोड गरी दुवै दिशामा हानिरहित पुनःस्थापन गर्न सकिन्छ
- DKIM क्यानोनिकलाइजेसन र सत्यापन: शून्य-रेगुलर हस्ताक्षर हेडर विश्लेषण; `relaxed` र `simple` हेडर-बडी क्यानोनिकलाइजेसन, फोल्ड हेडर पुनर्स्थापन, तलदेखि-माथित समान-नाम हेडर छनोट र TXT / कच्चा सार्वजनिक कुञ्जी-बाइट सत्यापन समर्थन
- SPF स्टेप्ड स्टेट मेसिन: IO-रहित `v=spf1` मेकानिज्म र मोडिफायर मूल्याङ्कन; अधिकतम 10 वटा DNS मेकानिज्म क्वेरी र अधिकतम 2 वटा खाली क्वेरीको फिउज बलाङ्क कडाइपूर्वक लागू
- DMARC नीति विश्लेषण र संरेखण: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` ट्याग विश्लेषण; स्ट्रिक्ट र लुज अर्गनाइजेसन डोमेन संरेखण र कस्टम अर्गनाइजेसन डोमेन एक्सट्र्याक्सन फङ्सन समर्थन
- आवश्यकताअनुसार सुविधा छनोट: डिफल्ट `send` + `verify` समर्थन; `send` वा `verify` मध्ये कुनै एक छुट्टै सक्रिय गर्न सकिन्छ

## प्रयोग प्रदर्शन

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

  // 1. RSA-2048 सङ्कुचित (p, q) निर्यात-पुनर्स्थापन र DKIM हस्ताक्षर-सत्यापन राउन्डट्रिप
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 हस्ताक्षर-सत्यापन राउन्डट्रिप
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF को IO-रहित स्टेप्ड स्टेट मेसिन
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

  // 4. DMARC नीति विश्लेषण र संरेखण निर्णय
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
