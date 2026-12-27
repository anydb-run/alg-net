# mail_auth_core

IO-රහිත ඊමේල් සත්‍යාපන මූලික ක්‍රියා පුස්තකාලයක්; DKIM, SPF පියවර-පාද ස්ථිති යන්ත්‍රය සහ DMARC ප්‍රතිපත්ති විශ්ලේෂණ-පෙළගැස්වීම ඇතුළත්; රෙගුලර් එක්ස්ප්‍රෙෂන් හෝ serde මත රඳා නොපවතී.

## ප්‍රධාන හැකියාවන්

- DKIM යතුරු සහ අත්සන්: RSA-2048-SHA256 සහ Ed25519-SHA256 සඳහා සහාය; RSA පෞද්ගලික යතුර ස්ථිර බයිට් 256ක මහා-අන්ත ප්‍රාථමික සංඛ්‍යා `p || q` ලෙස සංක්ෂිප්තව කේතනය කළ හැකි අතර ද්වි-දිශා මාර්ගීයව පාඩුවකින් තොරව යළි ස්ථාපනය කළ හැක
- DKIM සම්මතීකරණය සහ අත්සන් පරීක්ෂාව: රෙගුලර් එක්ස්ප්‍රෙෂන් නොමැතිව අත්සන් හෙඩරය විශ්ලේෂණය; `relaxed` සහ `simple` හෙඩර-ශරීර සම්මතීකරණය, කඩඉරි-හැරුණු හෙඩර යළි ස්ථාපනය, යටින් ඉහළට පුනරාවৃত্ত නාම හෙඩර තෝරාගැනීම සහ TXT / මූලික පොදු යතුරු බයිට් අත්සන් පරීක්ෂාව සඳහා සහාය
- SPF පියවර-පාද ස්ථිති යන්ත්‍රය: IO නොමැතිව `v=spf1` යාන්ත්‍රණ සහ සංශෝධක අගයන් ගණනය; DNS යාන්ත්‍රණ ප්‍රශ්න 10ක් දක්වා සහ හිස් ප්‍රශ්න 2ක් දක්වා දැඩිව සීමා කරන පරිපථ-කපා-හැරීම ක්‍රියාත්මක කරයි
- DMARC ප්‍රතිපත්ති විශ්ලේෂණය සහ පෙළගැස්වීම: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` ටැග් විශ්ලේෂණය; දැඩි සහ සැහැල්ලු සංවිධාන ක්ෂේත්‍ර පෙළගැස්වීමට සහ අභිරුචි සංවිධාන ක්ෂේත්‍ර ව්‍යුත්පන්න කිරීමේ ශ්‍රිතවලට සහාය
- අවශ්‍යතාව අනුව ලක්ෂණ කපා හැරීම: ඩිෆෝල්ට් `send` + `verify` සඳහා සහාය දක්වන අතර `send` හෝ `verify` වෙනමද සක්‍රිය කළ හැක

## භාවිතා නිදර්ශනය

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

  // 1. RSA-2048 සංක්ෂිප්ත (p, q) අපනයනය-යළි ස්ථාපනය සහ DKIM අත්සන්-පරීක්ෂණ චක්‍රය
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 අත්සන්-පරීක්ෂණ චක්‍රය
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO-රහිත පියවර-පාද ස්ථිති යන්ත්‍රය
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

  // 4. DMARC ප්‍රතිපත්ති විශ්ලේෂණය සහ පෙළගැස්වීම තීරණය
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
