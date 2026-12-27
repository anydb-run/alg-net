# mail_auth_core

పూర్తిగా IO లేని ఈమెయిల్ ధ్రువీకరణ ప్రిమిటివ్ లైబ్రరీ; DKIM, SPF స్టెప్-బై-స్టెప్ స్టేట్ మెషిన్, DMARC పాలసీ పార్సింగ్ మరియు అలైన్‌మెంట్‌లను కలిగి ఉంది; రెగ్యులర్ ఎక్స్‌ప్రెషన్‌లు లేదా serdeపై ఆధారపడదు.

## ప్రధాన సామర్థ్యాలు

- DKIM కీలు మరియు సంతకాలు: RSA-2048-SHA256 మరియు Ed25519-SHA256‌లను మద్దతు ఇస్తుంది; RSA ప్రైవేట్ కీని స్థిరమైన 256 బైట్ల ఎండీయన్ ప్రైమ్‌ల `p || q` రూపంలో సంక్షిప్తంగా ఎన్‌కోడ్ చేసి, రెండు దిశల్లో నష్టం లేకుండా పునరుద్ధరించవచ్చు
- DKIM క్యానానైజేషన్ మరియు సంతకం ధ్రువీకరణ: సంతకం హెడర్‌ను రెగ్యులర్ ఎక్స్‌ప్రెషన్‌లు లేకుండా పార్స్ చేస్తుంది; `relaxed` మరియు `simple` హెడర్-బాడీ క్యానానైజేషన్, ఫోల్డ్ చేయబడిన హెడర్‌ల విస్తరణ, అడుగు నుంచి పైకి పునరావృత నామ హెడర్ ఎంపిక, అలాగే TXT / మూల పబ్లిక్ కీ బైట్‌ల ధ్రువీకరణ‌లను మద్దతు ఇస్తుంది
- SPF స్టెప్-బై-స్టెప్ స్టేట్ మెషిన్: IO లేకుండా `v=spf1` మెకానిజం మరియు మోడిఫైయర్ విలువలను నిర్వహిస్తుంది; గరిష్ఠంగా 10 DNS మెకానిజం క్వెరీలు మరియు గరిష్ఠంగా 2 ఖాళీ క్వెరీల ఫ్యూజ్‌ను కఠినంగా అమలు చేస్తుంది
- DMARC పాలసీ పార్సింగ్ మరియు అలైన్‌మెంట్: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` ట్యాగ్‌లను పార్స్ చేస్తుంది; స్ట్రిక్ట్ మరియు లూజ్ ఓర్గనైజేషనల్ డొమెయిన్ అలైన్‌మెంట్‌లతో పాటు కస్టమ్ ఓర్గనైజేషనల్ డొమెయిన్ ఎక్స్‌ట్రాక్షన్ ఫంక్షన్‌లను కూడా మద్దతు ఇస్తుంది
- అవసరాన్ని బట్టి ఫీచర్‌లను తొలగించవచ్చు: డిఫాల్ట్‌గా `send` + `verify`‌లను మద్దతు ఇస్తుంది; `send` లేదా `verify`‌లో ఏదైనా ఒకటిగా కూడా సక్రియం చేయవచ్చు

## ఉపయోగ ఉదాహరణ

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

  // 1. RSA-2048 సంక్షిప్త (p, q) ఎగుమతి-పునరుద్ధరణ మరియు DKIM సంతకం-ధ్రువీకరణ రౌండ్‌ట్రిప్
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 సంతకం-ధ్రువీకరణ రౌండ్‌ట్రిప్
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO లేని స్టెప్-బై-స్టెప్ స్టేట్ మెషిన్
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

  // 4. DMARC పాలసీ పార్సింగ్ మరియు అలైన్‌మెంట్ నిర్ణయం
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
