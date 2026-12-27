# mail_auth_core

បណ្តុំឧបករណ៍មូលដ្ឋានផ្ទៀងផ្ទាត់អ៊ីមែលដោយគ្មាន IO ទាំងស្រុង គ្របដណ្តប់លើ DKIM ម៉ាស៊ីនស្ថានភាពជំហាន SPF និងការវិភាគគោលនយោបាយ DMARC ដោយមិនពឹងផ្អែកលើ regular expression ឬ serde។

## សមត្ថភាពស្នូល

- សោ និងសញ្ញា DKIM៖ គាំទ្រ RSA-2048-SHA256 និង Ed25519-SHA256 សោឯកជន RSA អាចកូដកម្មជាចំនួនគត់ធំបែប big-endian ទំហំថេរ 256 បៃតូ `p || q` ហើយអាចស្តារឡើងវិញទាំងសងខាងដោយគ្មានការបាត់បង់ទិន្នន័យ
- ការធ្វើស្តង់ដារ និងផ្ទៀងផ្ទាត់សញ្ញា DKIM៖ វិភាគក្បាលសញ្ញាដោយគ្មាន regular expression គាំទ្រការធ្វើស្តង់ដារក្បាល និងខ្លឹមសារបែប `relaxed` និង `simple` ការស្តារក្បាលដែលត្រូវបានបត់ឡើងវិញ ការជ្រើសរើសក្បាលដែលមានឈ្មោះដូចគ្នាពីក្រោមឡើងលើ និងការផ្ទៀងផ្ទាត់ TXT / បៃតូសោសាធារណៈដើម
- ម៉ាស៊ីនស្ថានភាពជំហាន SPF៖ បើកដំណើរការយន្តការ និងការគណនាតួកែប្រែ `v=spf1` ដោយគ្មាន IO អនុវត្តយ៉ាងតឹងរ៉ឹងកំណត់ការស្វែងរកយន្តការ DNS ច្រើនបំផុត 10 ដង និងការផ្អាកដោយសារការស្វែងរកទទេច្រើនបំផុត 2 ដង
- ការវិភាគ និងការត្រួតពិនិត្យតាមគោលនយោបាយ DMARC៖ វិភាគស្លាក `p` `sp` `adkim` `aspf` `pct` `rua` `ruf` គាំទ្រការត្រួតពិនិត្យតាមដែនអង្គភាពបែបតឹងរ៉ឹង និងបន្ធូរ ព្រមទាំងអនុគមន៍ដកដែនអង្គភាពដោយផ្ទាល់ខ្លួន
- ការកាត់បន្ថយលក្ខណៈតាមតម្រូវការ៖ គាំទ្រ `send` + `verify` ជាប្រក្រតី ក៏អាចបើកប្រើតែ `send` ឬ `verify` ដោយឡែកផងដែរ

## ឧទាហរណ៍ប្រើប្រាស់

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

  // 1. ការនាំចេញ និងស្តារឡើងវិញ (p, q) បែបចង្អៀត RSA-2048 ព្រមទាំងការផ្តិត និងផ្ទៀងផ្ទាត់ DKIM ពេញមួយវដ្ត
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. ការផ្តិត និងផ្ទៀងផ្ទាត់ Ed25519 ពេញមួយវដ្ត
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF ម៉ាស៊ីនស្ថានភាពដំណើរការជាជំហាន គ្មាន IO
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

  // 4. DMARC ការបកស្រាយគោលនយោបាយ និងការវិនិច្ច័យការតម្រៀបគ្នា
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
