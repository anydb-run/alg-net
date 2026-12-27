# mail_auth_core

Bibliotekë primitive për autentikimin e postës elektronike pa I/O, që përfshin DKIM-in, makinën me gjendje për hapat e SPF-it, si dhe analizimin dhe përputhjen e politikave DMARC, pa vartësi ndaj shprehjeve të rregullta e serde.

## Aftësitë kryesore

- Çelësat dhe nënshkrimet DKIM: mbështet RSA-2048-SHA256 dhe Ed25519-SHA256; çelësi privat RSA mund të kodohet kompakt si numra primë me renditje byte-sh të mëdha (big-endian) me gjatësi fikse 256 byte `p || q` dhe të rivendoset pa humbje në të dyja drejtimet
- Normalizimi dhe verifikimi DKIM: analizim i kokëzës së nënshkrimit pa shprehje të rregullta, mbështet normalizim `relaxed` dhe `simple` për kokëzën dhe trupin, rivendosjen e kokëzave të thurura, zgjedhjen e kokëzave me emër të njëjtë nga poshtë lart, si dhe verifikimin me TXT / me byte-t e çelësit publik fillestar
- Makinë me gjendje SPF: drejton pa I/O vlerësimin e mekanizmit `v=spf1` dhe modifikuesve, zbaton rreptësisht deri në 10 kërkesa DNS për mekanizma dhe deri në 2 kërkesa bosh si ndërprerje
- Analizimi dhe përputhja e politikave DMARC: analizon etiketat `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`, mbështet përputhjen e domenit organizativ në mënyrë strikte dhe të lehtë, si dhe funksione të personalizuara për nxjerrjen e domenit organizativ
- Veçoritë sipas nevojës: mbështet parazgjedhjen `send` + `verify`, mund të aktivizohen veçmas `send` ose `verify`

## Shembull përdorimi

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

  // 1. Eksportimi kompakt dhe rivendosja e (p, q) për RSA-2048, si dhe cikël nënshkrimi-verifikimi DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Cikël nënshkrimi-verifikimi Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Makinë me gjendje SPF pa I/O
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

  // 4. Analizimi i politikave DMARC dhe përcaktimi i përputhjes
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
