# mail_auth_core

Et rent, IO-fritt bibliotek for e-postautentiseringsprimitiver som dekker DKIM, SPF-trinnmaskiner og DMARC-strategianalyse og -justering, uten avhengighet av regulære uttrykk eller serde.

## Kjernefunksjonalitet

- DKIM-nøkler og signaturer: Støtter RSA-2048-SHA256 og Ed25519-SHA256. RSA-privatnøkler kan komprimeres til et fast 256 byte stort endiansk primtall `p || q` og gjenskapes taptfritt i begge retninger.
- DKIM-normalisering og signaturverifisering: Analyserer signaturhoder uten regulære uttrykk, støtter `relaxed`- og `simple`-normalisering av hoder og kropp, gjenoppretting av sammenfalte hoder, valg av dupliserte hoder nedenfra og opp, samt verifisering av TXT- og råpublikumnøkkelbytes.
- SPF-trinnmaskine: IO-fri kjøring av `v=spf1`-mekanismer og evaluering av modifikatorer, med streng begrensning til maksimalt 10 DNS-mekanismeforespørsler og maksimalt 2 avbrudd ved tomme forespørsler.
- DMARC-strategianalyse og -justering: Analyserer taggene `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` og `ruf`, og støtter streng og løs justering av organisasjonsdomener samt tilpassede funksjoner for uttrekking av organisasjonsdomener.
- Valgfri tilpasning av funksjoner: Støtter standardinnstillingen `send` + `verify`, men kan også aktivere bare `send` eller `verify`.

## Brukseksempel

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

  // 1. Kompakt eksport og gjenoppretting av RSA-2048 (p, q) samt rundtur med DKIM-signering og -verifisering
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

  // 3. IO-fri SPF-trinnmaskine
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

  // 4. DMARC-strategianalyse og vurdering av justering
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
