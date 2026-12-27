# mail_auth_core

Eine rein IO-freie E-Mail-Authentifizierungsprimitiv-Bibliothek, die DKIM, einen SPF-Schritt-zu-Schritt-Zustandsautomaten sowie die DMARC-Richtlinienanalyse und -Abgleichung umfasst – ohne Abhängigkeit von regulären Ausdrücken oder serde.

## Kernfunktionen

- DKIM-Schlüssel und -Signaturen: Unterstützt RSA-2048-SHA256 und Ed25519-SHA256. RSA-Private-Schlüssel lassen sich kompakt als feste 256-Byte-big-endian-Primzahlen `p || q` kodieren und verlustfrei bidirektional wiederherstellen.
- DKIM-Kanonisierung und Signaturprüfung: Signatur-Header werden ohne reguläre Ausdrücke geparst. Unterstützt die Header- und Body-Kanonisierung nach `relaxed` und `simple`, die Wiederherstellung umgebrochener Header, die Auswahl gleichnamiger Header von unten nach oben sowie die Prüfung von TXT- und rohen Public-Key-Bytes.
- SPF-Schritt-zu-Schritt-Zustandsautomat: IO-freie Auswertung von `v=spf1`-Mechanismen und Modifikatoren mit strikter Begrenzung auf maximal 10 DNS-Mechanismusabfragen und maximal 2 Abbrüche aufgrund leerer Abfragen.
- DMARC-Richtlinienanalyse und -Abgleichung: Analysiert die Tags `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` und `ruf`. Unterstützt strengen und lockeren Abgleich von Organisationsdomänen sowie benutzerdefinierte Funktionen zur Extraktion von Organisationsdomänen.
- Bedarfsgerechte Merkmalsauswahl: Standardmäßig werden `send` + `verify` unterstützt; alternativ können auch nur `send` oder nur `verify` aktiviert werden.

## Anwendungsbeispiele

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

  // 1. Kompakter Export und Wiederherstellung von RSA-2048-Primzahlen (p, q) sowie bidirektionaler DKIM-Signatur- und Prüfungs-Test
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Bidirektionaler Ed25519-Signatur- und Prüfungs-Test
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. IO-freier SPF-Schritt-zu-Schritt-Zustandsautomat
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

  // 4. DMARC-Richtlinienanalyse und Abgleichungsentscheidung
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
