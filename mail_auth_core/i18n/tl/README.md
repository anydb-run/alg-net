# mail_auth_core

Isang pure, zero-I/O na library ng mga primitive para sa email authentication, na sumasaklaw sa DKIM, SPF state machine, at pagsusuri at alignment ng DMARC policy, nang hindi umaasa sa regular expressions o serde.

## Mga pangunahing kakayahan

- Mga DKIM key at signature: Sinusuportahan ang RSA-2048-SHA256 at Ed25519-SHA256; ang RSA private key ay maaaring i-encode nang siksik bilang fixed na 256-byte big-endian prime na `p || q` at maibalik nang walang pagkawala sa parehong direksyon
- DKIM canonicalization at signature verification: Zero-regex na pagsusuri ng signature header, sumusuporta sa `relaxed` at `simple` canonicalization ng header at body, pag-restore ng folded headers, bottom-up na pagpili ng duplicate headers, at verification gamit ang TXT / raw public-key bytes
- SPF state machine: Zero-I/O na pag-drive sa `v=spf1` mechanism at modifier evaluation, mahigpit na ipinapatupad ang hanggang 10 DNS mechanism query at hanggang 2 empty query na circuit breaker
- Pagsusuri at alignment ng DMARC policy: Sinusuri ang mga tag na `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`, sumusuporta sa strict at relaxed na organizational domain alignment at custom organizational domain extraction function
- Pag-trim ng mga feature ayon sa pangangailangan: Sinusuportahan ang default na `send` + `verify`, o maaaring i-enable nang hiwalay ang `send` o `verify`

## Demo ng paggamit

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

  // 1. Siksik na (p, q) export at restore para sa RSA-2048, at round-trip ng DKIM signing at verification
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Round-trip ng Ed25519 signing at verification
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Zero-I/O na SPF state machine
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

  // 4. Pagsusuri ng DMARC policy at pagtukoy ng alignment
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
