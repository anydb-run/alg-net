# mail_auth_core

Teljesen IO-mentes e-mail-hitelesítési primitívkönyvtár; a DKIM, az SPF lépésenkénti állapotgép és a DMARC-szabályzatok elemzése valamint illeszkedése szerepel benne, reguláris kifejezések és serde nélkül.

## Fő képességek

- DKIM-kulcsok és -aláírások: RSA-2048-SHA256 és Ed25519-SHA256 támogatása; az RSA-privát kulcs tömören, rögzített 256 bájtos big-endian prímszámokként (`p || q`) kódolható, és kétirányban, veszteségmentesen visszaállítható
- DKIM-kanonizálás és aláíráshitelesítés: reguláris kifejezések nélküli aláírási fejléc-elemzés; `relaxed` és `simple` fejléc- és testkanonizálás, behúzott fejlécek visszaállítása, az azonos nevű fejlécek alulról felfelé történő kiválasztása, valamint TXT- és nyers nyilvános kulcsbájtok alapján való hitelesítés
- SPF lépésenkénti állapotgép: IO-mentes `v=spf1` mechanizmusok és módosítók értékelése; szigorúan betartva a legfeljebb 10 DNS-mechanizmuslekérdezési és a legfeljebb 2 üres lekérdezés utáni megszakítási korlátot
- DMARC-szabályzatok elemzése és illeszkedése: a `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` és `ruf` címkék elemzése; szigorú és laza szervezeti domain-illeszkedés, valamint testreszabott szervezeti domain-kinyerési függvény támogatása
- Jellemzők igény szerinti kivágása: alapértelmezetten a `send` és a `verify` egyaránt engedélyezett; külön is aktiválható a `send` vagy a `verify`

## Használati példa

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

  // 1. RSA-2048 tömör (p, q) kinyerése és visszaállítása, valamint DKIM-aláírás- és -ellenőrzési körforgás
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 aláírás- és ellenőrzési körforgás
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO-mentes lépésenkénti állapotgépe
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

  // 4. DMARC-szabályzatok elemzése és illeszkedési döntés
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
