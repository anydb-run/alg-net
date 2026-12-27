# mail_auth_core

Llyfrgell bwrw ymlaen ar gyfer dilysu e-bost, yn lân heb unrhyw IO, sy'n cwmpasu DKIM, peiriant cyflwr camu SPF a dadansoddi a chysoni polisïau DMARC, heb ddibynnu ar fynegion rheolaidd na serde.

## Alluoedd craidd

- Allweddi a llofnodion DKIM: yn cefnogi RSA-2048-SHA256 ac Ed25519-SHA256; gellir cyfiferu allweddi preifat RSA fel rhifau cryno 256 bait mawr-end `p || q`, gyda ailgyfnerthu difwliog yn ddwyochrog
- Cysoni a dilysu DKIM: dadansoddi penau llofnod heb fynegion rheolaidd, yn cefnogi cysoni pen a chorff `relaxed` a `simple`, adfer penau plygedig, dewis penau dyblygu o'r gwaelod i fyny, a dilysu llofnod drwy TXT neu feintiau allweddi cyhoeddus gwreiddiol
- Peiriant cyflwr camu SPF: gweithredu mecanweithiau `v=spf1` a gwerthuso addaswyr heb IO, gan ddilyn yn llym hyd at 10 ymholiad mechanwaith DNS a hyd at 2 ymholiad gwag fel toriad cywair
- Dadansoddi a chysoni polisïau DMARC: dadansoddi labeli `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` a `ruf`, yn cefnogi cysoni parth sefydliadol llym a llyfn ac ffwythiant tynnu parth sefydliadol addasol
- Thori nodweddion yn ôl angen: yn cefnogi `send` + `verify` yn ddiofyn, neu alluogi `send` neu `verify` ar wahân

## Dangosiad defnydd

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

  // 1. Allforio ac ailgyfnerthu (p, q) cryno RSA-2048 a chylch trolofnodi-dilysu DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Cylch trolofnodi-dilysu Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Peiriant cyflwr camu SPF heb IO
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

  // 4. Dadansoddi polisïau DMARC a phenderfynu cysoni
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
