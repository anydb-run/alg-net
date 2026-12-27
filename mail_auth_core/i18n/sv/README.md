# mail_auth_core

Helt I/O-fritt bibliotek för e-postautentiseringsprimitiver som täcker DKIM, SPF:s stegvisa tillståndsmaskin och DMARC-strategianalys med överensstämmelse, utan beroende av reguljära uttryck eller serde.

## Kärnfunktioner

- DKIM-nycklar och signaturer: Stöder RSA-2048-SHA256 och Ed25519-SHA256. RSA-privatnycklar kan kompakt kodas som fast 256-byte big-endian-primtalsform `p || q` och förlustfritt återställas i båda riktningarna
- DKIM-normalisering och signaturverifiering: Tolkning av signaturhuvuden utan reguljära uttryck, stöder `relaxed` och `simple` för normalisering av huvud och kropp, återställning av vikta huvuden, val av huvuden med samma namn från botten och uppåt samt verifiering med TXT eller råa publika nyckelbytes
- SPF:s stegvisa tillståndsmaskin: I/O-fri körning av `v=spf1`-mekanismer och utvärdering av modifierare, med strikt begränsning till högst 10 DNS-mekanismförfrågningar och högst 2 avbrott vid tomma förfrågningar
- DMARC-strategianalys och överensstämmelse: Analyserar taggarna `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` och `ruf`, samt stöder strikt och flexibel överensstämmelse för organisationsdomäner och anpassade funktioner för extrahering av organisationsdomäner
- Anpassning av funktioner efter behov: Stöder standardinställningen `send` + `verify`, men `send` eller `verify` kan även aktiveras separat

## Användningsexempel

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

  // 1. Kompakt (p, q)-export och återställning för RSA-2048 samt DKIM-signering och verifiering
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519-signering och verifiering
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF:s I/O-fria stegvisa tillståndsmaskin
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

  // 4. DMARC-strategianalys och bedömning av överensstämmelse
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
