# mail_auth_core

Biblioteka za primitivne operacije provjere autentičnosti e-pošte, potpuno bez I/O operacija, koja obuhvaća DKIM, stanjski stroj SPF-a i analizu usklađenosti s politikom DMARC-a; ne ovisi o regularnim izrazima ni serdeu.

## Ključne sposobnosti

- DKIM ključevi i potpisi: podržani su RSA-2048-SHA256 i Ed25519-SHA256; privatni RSA ključ može se kompaktno kodirati kao fiksni 256-bajtni big-endian par prostih brojeva `p || q` te bez gubitka informacija obnoviti u oba smjera
- DKIM normalizacija i provjera potpisa: analiza zaglavlja potpisa bez regularnih izraza, uz podršku za normalizaciju zaglavlja i tijela u načinima `relaxed` i `simple`, obnovu sklopljenih zaglavlja, odabir zaglavlja s istim imenom odozdo prema gore te provjeru potpisa pomoću TXT zapisa ili sirovih bajtova javnog ključa
- Stanjski stroj SPF-a: pokretanje mehanizma `v=spf1` i evaluacija modifikatora bez I/O operacija, uz strogo poštivanje ograničenja od najviše 10 DNS upita za mehanizme i najviše 2 prekida zbog praznih upita
- Analiza politike DMARC-a i usklađenost: analiza oznaka `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` i `ruf`, uz podršku za strogu i popustljivu usklađenost organizacijskih domena te prilagodivu funkciju izdvajanja organizacijske domene
- Prilagodba značajki prema potrebi: podržane su zadane značajke `send` + `verify`, a mogu se zasebno omogućiti i `send` ili `verify`

## Primjer upotrebe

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

  // 1. Kompaktni izvoz i obnova RSA-2048 (p, q) te ciklus DKIM potpisivanja i provjere
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ciklus Ed25519 potpisivanja i provjere
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Stanjski stroj SPF-a bez I/O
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

  // 4. Analiza politike DMARC-a i utvrđivanje usklađenosti
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
