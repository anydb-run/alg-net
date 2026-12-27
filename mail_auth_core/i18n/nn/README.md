# mail_auth_core

Eit rein I/O-fritt bibliotek for e-postautentiseringsprimitivar, som omfattar DKIM, SPF-stegmaskinar og DMARC-strategianalyse og -tilpassing, utan avhengnad av regulære uttrykk eller serde.

## Kjernefunksjonalitet

- DKIM-nøklar og signaturar: Støttar RSA-2048-SHA256 og Ed25519-SHA256. RSA-privatnøklar kan kodast kompakt som eit fast 256 byte stort stor-endian primtall `p || q` og rekonstruerast taplaust i begge retningar.
- DKIM-normalisering og signaturverifisering: Analyse av signaturhovud utan regulære uttrykk, støttar `relaxed`- og `simple`-normalisering av hovud og kropp, gjenoppretting av folda hovud, val av hovud med same namn frå botn og opp, samt verifisering mot TXT- eller rått offentleg nøkkelbyteinnhald.
- SPF-stegmaskin: I/O-fri køyring av `v=spf1`-mekanismar og evaluering av modifikatorar, med streng gjennomføring av høgst 10 DNS-mekanismeforespurnader og avbrot etter høgst 2 tomme førespurnader.
- DMARC-strategianalyse og -tilpassing: Analyserer taggane `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` og `ruf`, og støttar streng og laus tilpassing av organisasjonsdomene samt tilpassa funksjonar for å hente ut organisasjonsdomene.
- Valfri utskåring av funksjonar: Støttar standard `send` + `verify`, men kan òg aktivere berre `send` eller berre `verify`.

## Brukardemonstrasjon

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

  // 1. Kompakt eksport og rekonstruksjon av RSA-2048 (p, q) samt rundtur med DKIM-signering og -verifisering
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Rundtur med Ed25519-signering og -verifisering
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. I/O-fri SPF-stegmaskin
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

  // 4. DMARC-strategianalyse og vurdering av tilpassing
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
