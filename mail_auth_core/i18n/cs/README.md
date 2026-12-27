# mail_auth_core

Knihovna primitivů pro ověřování e-mailů zcela bez I/O, pokrývající DKIM, stavový stroj SPF a analýzu a zarovnání politiky DMARC, bez závislosti na regulárních výrazech a serde.

## Klíčové schopnosti

- Klíče a podpisy DKIM: podporuje RSA-2048-SHA256 a Ed25519-SHA256, soukromý klíč RSA lze kompaktně zakódovat do pevně 256 bajtů jako big-endian prvočísel `p || q` a bez ztráty dat ho dvousměrně obnovit
- Normalizace a ověřování podpisů DKIM: analýza hlaviček podpisu bez regulárních výrazů, podpora normalizace hlaviček a těla ve stylu `relaxed` a `simple`, obnovení zalamovaných hlaviček, výběr duplicitních hlaviček zdola nahoru a ověřování pomocí TXT nebo surových bajtů veřejného klíče
- Stavový stroj SPF: I/O nezávislé vyhodnocování mechanismů `v=spf1` a modifikátorů, striktní limit maximálně 10 dotazů na mechanismy DNS a maximálně 2 prázdné dotazy s přerušením
- Analýza a zarovnání politiky DMARC: rozbor značek `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` a `ruf`, podpora striktního i uvolněného zarovnání domén organizace a uživatelsky definované funkce pro extrakci domény organizace
- Volitelné ořezávání funkcí: výchozí podpora `send` + `verify`, lze samostatně povolit pouze `send` nebo `verify`

## Ukázka použití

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

  // 1. Kompaktní export a obnovení (p, q) pro RSA-2048 a zpětný tok podpisu a ověření DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Zpětný tok podpisu a ověření Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. I/O nezávislý stavový stroj SPF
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

  // 4. Analýza politiky DMARC a určení zarovnání
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
