# mail_auth_core

Pilnīgi bez ievadēm/izlādēm darbojošās e-pasta autentifikācijas primitīvu bibliotēka, kas ietver DKIM, SPF soļu stāvokļu automātu un DMARC politikas analīzi ar saskaņošanu; neatkarīga no regulārajām izteiksmēm un serde.

## Galvenās iespējas

- DKIM atslēgas un paraksti: atbalsta RSA-2048-SHA256 un Ed25519-SHA256; RSA privāto atslēgu var kompakti kodēt kā fiksēta 256 baitu lielendaina pirmskaitļu formātu `p || q` un abvirzienā bez zudumiem atjaunot
- DKIM normalizācija un parakstu verifikācija: paraksta galvenes parsēšana bez regulārajām izteiksmēm; atbalsta `relaxed` un `simple` galvenes/ķermeņa normalizāciju, salocītu galvju atjaunošanu, dublēto galvju izvēli no apakšas uz augšu, kā arī TXT / sākotnējās publiskās atslēgas baitu verifikāciju
- SPF soļu stāvokļu automāts: bez ievadēm/izlādēm `v=spf1` mehānismu un modifikatoru izvērtēšana; stingri ievēro ne vairāk kā 10 DNS mehānismu vaicājumus un ne vairāk kā 2 tukšo vaicājumu pārtraukumu
- DMARC politikas analīze un saskaņošana: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` atzīmju parsēšana; atbalsta stingru un brīvu organizācijas domēna saskaņošanu un pielāgotas organizācijas domēna izdalīšanas funkcijas
- Funkciju atsevišķa izvēle pēc vajadzības: pēc noklusējuma aktivi `send` + `verify`, taču var aktivizēt tikai `send` vai tikai `verify`

## Lietošanas piemēri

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

  // 1. RSA-2048 kompakta (p, q) eksportēšana, atjaunošana un DKIM paraksta izveides/verifikācijas cikls
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 paraksta izveides/verifikācijas cikls
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF bez ievadēm/izlādēm soļu stāvokļu automāts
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

  // 4. DMARC politikas analīze un saskaņošanas noteikšana
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
