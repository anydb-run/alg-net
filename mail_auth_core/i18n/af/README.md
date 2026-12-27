# mail_auth_core

'n Volledig IO-vrye e-pos-authentikasie-primitiewe-biblioteek, wat DKIM, SPF-stapstaatsmasien en DMARC-beleid-ontleding en -afstemming insluit, sonder afhanklikheid van regex-tekenreekses en serde.

## Kernvermoëns

- DKIM-sleutels en -handtekeninge: ondersteun RSA-2048-SHA256 en Ed25519-SHA256; RSA-privaatsleutels kan kompakt gekodeer word as vasstaande 256-byt groot-end priemgetalle `p || q` en bidireksioneel verliesloos herstel word
- DKIM-normalisasie en -handtekeningverifikasie: nul-regex-ontleding van handtekening-headers; ondersteun `relaxed` en `simple` kop- en liggaamnormalisasie, gevou-kop-herstel, onder-na-bo dupliseerkop-keuse en TXT / ruwe openbare-sleutelbytverifikasie
- SPF-stapstaatsmasien: IO-vrye drywing van `v=spf1` meganisme- en modifikatorevaluerings; streng toepassing van maksimaal 10 DNS-meganisme-aandrade en maksimaal 2 leë-aandrade-onderbreekings
- DMARC-beleid-ontleding en -afstemming: ontleed `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`-etikette; ondersteun streng en ontspanne organisasiedom-afstemming en aangepaste organisasiedom-ekstraksiefunksies
- Eienskappe afgebou soos vereis: ondersteun verstek `send` + `verify`; kan ook `send` of `verify` apart aktiveer

## Gebruikdemo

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

  // 1. RSA-2048 kompakte (p, q) uitvoer- en -herstel met DKIM teken- en verifiseerrondloop
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 teken- en verifiseerrondloop
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO-vrye stapstaatsmasien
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

  // 4. DMARC-beleid-ontleding en -afstemmingsoordeel
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
