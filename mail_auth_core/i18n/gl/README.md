# mail_auth_core

Biblioteca puramente sen IO de primitivas de autenticación de correo electrónico, que abrangue DKIM, a máquina de estados de pasadas de SPF e o alinamento da análise de políticas DMARC, sen dependencias de expresións regulares nin de serde.

## Capacidades nucleares

- Chaves e sinaturas DKIM: compatíbel con RSA-2048-SHA256 e Ed25519-SHA256, a chave privada RSA pódese codificar compactamente como primos big-endian de 256 bytes fixos `p || q` e restaurar sin perda bidireccionalmente
- Normalización e verificación de sinaturas DKIM: análise das cabecillas de sinatura sen expresións regulares, compatibilidade con normalización de cabeceiras e corpo `relaxed` e `simple`, restauración de cabeceiras plegadas, selección de cabeceiras duplicadas de abaixo cara a arriba e verificación de sinaturas con TXT / bytes da chave pública orixinal
- Máquina de estados de pasadas SPF: avaliación sen IO dos mecanismos e modificadores de `v=spf1`, aplicando estritamente un máximo de 10 consultas DNS de mecanismos e un cortacircuito de 2 consultas baleiras
- Análise e alinamento de políticas DMARC: análise das etiquetas `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`, compatibilidade con alinamento estrito e laxo do dominio organizativo e funcións de extracción de dominio organizativo a medida
- Características recortadas segundo a necesidade: admite por defecto `send` + `verify`, tamén se pode activar `send` ou `verify` individualmente

## Demostración de uso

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

  // 1. Exportación e restauración do (p, q) compacto de RSA-2048 e ida e volta de sinatura/verificación DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ida e volta de sinatura/verificación Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Máquina de estados de pasadas SPF sen IO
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

  // 4. Análise de política DMARC e determinación de alinamento
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
