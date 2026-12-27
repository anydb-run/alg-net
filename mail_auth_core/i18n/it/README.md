# mail_auth_core

Libreria di primitive per l'autenticazione email puramente senza IO, che copre DKIM, la macchina a stati per SPF e l'analisi e l'allineamento delle policy DMARC, senza dipendere da espressioni regolari né da serde.

## Funzionalità principali

- Chiavi e firme DKIM: supporta RSA-2048-SHA256 ed Ed25519-SHA256; le chiavi private RSA possono essere codificate in modo compatto come interi primi big-endian fissi da 256 byte `p || q` e ripristinate senza perdita in entrambe le direzioni
- Normalizzazione e verifica DKIM: analisi dell'intestazione della firma senza espressioni regolari, supporta la normalizzazione di intestazioni e corpo in modalità `relaxed` e `simple`, il ripristino delle intestazioni ripiegate, la selezione bottom-up delle intestazioni duplicate e la verifica tramite record TXT o byte della chiave pubblica grezza
- Macchina a stati per SPF: valuta senza IO i meccanismi `v=spf1` e i modificatori, rispettando rigorosamente un massimo di 10 query DNS per i meccanismi e un limite di 2 query vuote per l'interruzione
- Analisi e allineamento delle policy DMARC: analizza i tag `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` e `ruf`, supportando l'allineamento del dominio organizzativo in modalità stretta e flessibile, oltre a funzioni personalizzate per l'estrazione del dominio organizzativo
- Abilitazione delle funzionalità su richiesta: supporta per default `send` + `verify`, consentendo anche di abilitare separatamente solo `send` o solo `verify`

## Esempi d'uso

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

  // 1. Esportazione e ripristino compatti (p, q) di RSA-2048 e ciclo completo di firma e verifica DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ciclo completo di firma e verifica Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Macchina a stati senza IO per SPF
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

  // 4. Analisi della policy DMARC e determinazione dell'allineamento
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
