# mail_auth_core

IO-vaba e-posti autentimise primitiivide teek, hõlmab DKIM'i, SPF sammulist olekumasinat ja DMARC-i polsi ülekirja ning kohandust, ilma regulaaravalduste ja serde sõltuvusteta.

## Põhilised võimed

- DKIM võtmed ja allkirjad: toetab RSA-2048-SHA256 ja Ed25519-SHA256, RSA privaatvõtit saab tihedalt kodeerida 256-baidise big-endiaan paigana `p || q` ning kahepoolselt kaotuseta taastada
- DKIM normaliseerimine ja allkirja kontroll: regulaaravaldusteta allkirja peade ülekiri, toetab `relaxed` ja `simple` pea-ja-kirje normaliseerimist, kokkupandud peade taastamist, alt-ülesse samanimeliste peade valikut ning allkirja kontrolli TXT-kirjedega või algsete avaliku võtme baitega
- SPF sammuline olekumasin: IO-vaba `v=spf1` mehhanismide ja modifikaatorite väärtustamine, rangelt piirates maksimaalselt 10 DNS mehhanismi päringut ja maksimaalselt 2 tühja päringu katkestust
- DMARC polsi ülekiri ja kohandus: loeb määretähed `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`, toetab ranget ja lõdva organisatsioondomeeni kohandust ning kohandatud organisatsioondomeeni väljaandmise funktsiooni
- Omaduste kohandamine vajaduse järgi: toetab vaikimisi `send` + `verify`, võimalik on ka ainult `send` või `verify` aktiveerimine

## Kasutamise näide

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

  // 1. RSA-2048 tihedate (p, q) ekspordi taastamine ja DKIM allkirja kontrolli ringkäik
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 allkirja kontrolli ringkäik
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO-vaba sammuline olekumasin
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

  // 4. DMARC polsi ülekiri ja kohanduse otsus
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
