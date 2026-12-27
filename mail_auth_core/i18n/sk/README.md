# mail_auth_core

Čisto bez IO knižnica primitív pre autentifikáciu e-mailov, zahŕňajúca DKIM, SPF krokový stavový automat a analýzu a zarovnanie zásad DMARC, bez závislosti od regulárnych výrazov a serde.

## Hlavné schopnosti

- DKIM kľúče a podpisy: Podporuje RSA-2048-SHA256 a Ed25519-SHA256, súkromný kľúč RSA možno kompaktným spôsobom zakódovať do pevného 256-bajtového big-endianového predstavenia prvočísel `p || q` a bezstratovo obojsmerne obnoviť
- DKIM normalizácia a overovanie podpisu: Analýza hlavičky podpisu bez regulárnych výrazov, podpora normalizácie hlavičky a tela `relaxed` a `simple`, obnovenie skladaných hlavičiek, výber duplicitných hlavičiek zdola nahor a overovanie podpisu pomocou TXT záznamu alebo surových bajtov verejného kľúča
- SPF krokový stavový automat: Vyhodnocovanie mechanizmov a modifikátorov `v=spf1` riadené bez IO, prísne dodržiavanie maximálne 10 dopytov DNS pre mechanizmy a maximálne 2 dopyty s prázdny výsledok pred prerušením
- Analýza a zarovnanie zásad DMARC: Analyzuje značky `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`, podporuje striktne aj uvoľnené zarovnanie organizačnej domény a vlastnú funkciu extrakcie organizačnej domény
- Funkcie podľa potreby: Predvolene podporuje `send` + `verify`, možno však samostatne aktivovať iba `send` alebo `verify`

## Ukážka použitia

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

  // 1. Kompaktný export a obnovenie (p, q) pre RSA-2048 a obojsmerný test podpisy a overenia DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Obojsmerný test podpisy a overenia Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF krokový stavový automat bez IO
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

  // 4. Analýza zásad DMARC a určenie zarovnania
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
