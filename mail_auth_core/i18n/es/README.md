# mail_auth_core

Biblioteca de primitivas de autenticación de correo sin E/S, que cubre DKIM, la máquina de estados por pasos de SPF y el análisis y alineación de políticas DMARC, sin depender de expresiones regulares ni de serde.

## Capacidades principales

- Claves y firmas DKIM: compatible con RSA-2048-SHA256 y Ed25519-SHA256; las claves privadas RSA pueden codificarse de forma compacta como primos big-endian de 256 bytes fijos `p || q` y restaurarse sin pérdida en ambos sentidos
- Normalización y verificación de firmas DKIM: análisis del encabezado de firma sin expresiones regulares; admite la normalización `relaxed` y `simple` de encabezado y cuerpo, la restauración de encabezados plegados, la selección ascendente de encabezados con nombres duplicados y la verificación mediante TXT o bytes de clave pública en bruto
- Máquina de estados por pasos para SPF: evalúa sin E/S los mecanismos y modificadores de `v=spf1`, aplicando estrictamente un máximo de 10 consultas de mecanismos DNS y un máximo de 2 consultas nulas antes de activar el corte
- Análisis y alineación de políticas DMARC: analiza las etiquetas `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` y `ruf`; admite la alineación estricta y flexible del dominio organizacional, así como funciones personalizadas para extraer dicho dominio
- Recorte de funcionalidades bajo demanda: admite por defecto `send` + `verify`, pero también permite activar únicamente `send` o `verify`

## Ejemplos de uso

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

  // 1. Exportación y restauración compactas de (p, q) para RSA-2048, y ciclo completo de firma y verificación DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ciclo completo de firma y verificación Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Máquina de estados por pasos para SPF sin E/S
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

  // 4. Análisis de políticas DMARC y determinación de la alineación
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
