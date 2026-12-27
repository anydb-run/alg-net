# mail_auth_core

Et rent, IO-frit bibliotek til e-mailautentificeringsprimitiver, der dækker DKIM, SPF-trinbaserede tilstandsmaskiner samt DMARC-politikanalyse og -overensstemmelse, uden afhængighed af regulære udtryk og serde.

## Kernemuligheder

- DKIM-nøgler og signaturer: Understøtter RSA-2048-SHA256 og Ed25519-SHA256; RSA-privatnøgler kan komprimeres til et fast 256-byte big-endian-primtal `p || q` og tabfrit gendannes i begge retninger.
- DKIM-normalisering og signaturverifikation: Fortolker signaturhoveder uden regulære udtryk; understøtter `relaxed` og `simple`-normalisering af hoveder og krop, gendannelse af foldede hoveder, bund-til-toppe valg af hoveder med samme navn samt verifikation af TXT- og råpublic-key-bites.
- SPF-trinmaskine: IO-fri kørsel af `v=spf1`-mekanismer og evaluering af modifikatorer med streng begrænsning på højst 10 DNS-mekanismeforespørgsler og højst 2 afbrydelser ved tomme forespørgsler.
- DMARC-politikanalyse og -overensstemmelse: Fortolker taggene `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` og `ruf`; understøtter streng og løs overensstemmelse af organisationsdomæner samt brugerdefinerede funktioner til udtrækning af organisationsdomæner.
- Funktioner kan tilpasses efter behov: Understøtter standardkonfigurationen `send` + `verify`, men kan også aktivere kun `send` eller kun `verify`.

## Brugsdemo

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

  // 1. Komprimeret RSA-2048 (p, q)-eksport og -gendannelse samt rundtur med DKIM-signering og -verifikation
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Rundtur med Ed25519-signering og -verifikation
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. IO-fri SPF-trinmaskine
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

  // 4. DMARC-politikanalyse og afgørelse af overensstemmelse
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
