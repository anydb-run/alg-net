# mail_auth_core

O bibliotecă de primitive pentru autentificarea e-mailurilor, complet fără IO, care acoperă DKIM, mașina de stări pe pași SPF și analiza și alinierea politicilor DMARC, fără dependențe de expresii regulate sau serde.

## Funcționalități principale

- Chei și semnături DKIM: suportă RSA-2048-SHA256 și Ed25519-SHA256; cheia privată RSA poate fi codificată compact ca o concatenare big-endian fixă de 256 de octeți `p || q` și restaurată bidirecțional fără pierderi
- Normalizare și verificare DKIM: analizare a antetului de semnătură fără expresii regulate, suportă normalizarea antetelor și a corpului în moduri `relaxed` și `simple`, restaurarea antetelor pliate, selecția antetelor cu nume identice de jos în sus și verificarea semnăturii prin TXT / octeții brute ai cheii publice
- Mașină de stări pe pași SPF: evaluarea mecanismelor și modificatorilor `v=spf1` fără IO, cu respectarea strictă a unui maxim de 10 interogări DNS pentru mecanisme și a unui maxim de 2 interogări goale până la declanșarea fuzibilului
- Analiza și alinierea politicilor DMARC: analizare a etichetelor `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`, suportă alinierea strictă și relaxată a domeniului organizațional, precum și funcții personalizate de extragere a domeniului organizațional
- Personalizare funcționalități: suportă implicit `send` + `verify`, dar permite și activarea separată a `send` sau `verify`

## Demonstrații de utilizare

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

  // 1. Exportare și restaurare compactă (p, q) pentru RSA-2048 și tur de semnare-verificare DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Tur de semnare-verificare Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Mașina de stări pe pași SPF fără IO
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

  // 4. Analiza politicii DMARC și determinarea alinierii
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
