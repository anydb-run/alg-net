# mail_auth_core

Una biblioteca de primitives d'autenticació de correu completament sense E/S, que abasta DKIM, la màquina d'estats pas a pas de SPF i l'anàlisi i alineació de polítiques DMARC, sense dependències d'expressions regulars ni de serde.

## Capacitats principals

- Claus i signatures DKIM: admet RSA-2048-SHA256 i Ed25519-SHA256; les claus privades RSA es poden codificar de manera compacta com un nombre primer big-endian fix de 256 bytes `p || q` i restaurar sense pèrdua en ambdues direccions
- Normalització i verificació de signatures DKIM: analitza els caps de signatura sense cap expressió regular; admet la normalització de cap i cos `relaxed` i `simple`, la restauració de caps replegats, la selecció de caps duplicats de baix cap amunt i la verificació de signatures mitjançant TXT o bytes de clau pública en brut
- Màquina d'estats pas a pas de SPF: avaluació dels mecanismes `v=spf1` i dels modificadors sense E/S, amb aplicació estricta d'un màxim de 10 consultes DNS de mecanismes i un tall de circuit després de com a màxim 2 consultes buides
- Anàlisi i alineació de polítiques DMARC: analitza les etiquetes `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` i `ruf`; admet l'alineació estricta i flexible del domini organitzatiu, així com funcions personalitzades per extreure el domini organitzatiu
- Talla de funcionalitats a demanda: admet per defecte `send` + `verify`, però també es poden activar individualment `send` o `verify`

## Demostració d'ús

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

  // 1. Exportació i restauració compactes de (p, q) per a RSA-2048, i recorregut de signatura i verificació DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Recorregut de signatura i verificació Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Màquina d'estats pas a pas de SPF sense E/S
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

  // 4. Anàlisi de polítiques DMARC i determinació de l'alineació
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
