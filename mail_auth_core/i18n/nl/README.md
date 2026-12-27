# mail_auth_core

Een zuivere, IO-vrije bibliotheek voor e-mailauthenticatieprimitieven, die DKIM, SPF-stapstatusmachines en DMARC-beleidsparsing en -uitlijning omvat, zonder afhankelijkheid van reguliere expressies of serde.

## Kernfunctionaliteiten

- DKIM-sleutels en -handtekeningen: ondersteunt RSA-2048-SHA256 en Ed25519-SHA256; RSA-privésleutels kunnen compact worden gecodeerd in een vaste 256-byte big-endian-indeling `p || q` en bidirectioneel verliesloos worden hersteld
- DKIM-normalisatie en -verificatie: analyseert handtekeningsheaders zonder reguliere expressies, ondersteunt `relaxed` en `simple` header- en bodynormalisatie, herstel van opgevouwen headers, bottom-up selectie van headers met een dubbele naam en verificatie op TXT- of ruwe publieke-sleutelbytes
- SPF-stapstatusmachine: stuurt de evaluatie van `v=spf1`-mechanismen en modifiers zonder IO, met strikte handhaving van maximaal 10 DNS-mechanismeanvragen en maximaal 2 onderbrekingen door lege aanvragen
- DMARC-beleidsparsing en -uitlijning: analyseert de tags `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` en `ruf`, en ondersteunt strikte en soepele uitlijning van organisatiedomeinen, evenals aangepaste functies voor het extraheren van organisatiedomeinen
- Kenmerken naar behoefte uitschakelen: standaard worden `send` en `verify` ondersteund; `send` of `verify` kan ook afzonderlijk worden ingeschakeld

## Gebruiksvoorbeelden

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

  // 1. Compacte (p, q)-export en -herstel van RSA-2048, en DKIM-handtekening en -verificatie in beide richtingen
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519-handtekening en -verificatie in beide richtingen
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. IO-vrije SPF-stapstatusmachine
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

  // 4. DMARC-beleidsparsing en beoordeling van de uitlijning
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
