# mail_auth_core

Biblioteca de primitivas de autenticação de e-mail puramente sem IO, abrangendo DKIM, máquina de estados progressiva para SPF e análise e alinhamento de políticas DMARC, sem depender de expressões regulares nem de serde.

## Capacidades principais

- Chaves e assinaturas DKIM: suporta RSA-2048-SHA256 e Ed25519-SHA256; a chave privada RSA pode ser codificada de forma compacta em um número primo big-endian fixo de 256 bytes `p || q` e restaurada sem perdas em ambas as direções
- Normalização e verificação de assinaturas DKIM: análise do cabeçalho de assinatura sem expressões regulares, com suporte a normalização de cabeçalhos e corpo nos modos `relaxed` e `simple`, restauração de cabeçalhos dobrados, seleção de baixo para cima de cabeçalhos com nomes duplicados e verificação de assinatura via TXT ou bytes brutos da chave pública
- Máquina de estados progressiva para SPF: avaliação sem IO de mecanismos e modificadores `v=spf1`, com limites estritos de no máximo 10 consultas DNS de mecanismos e 2 consultas vazias antes do acionamento do disjuntor
- Análise e alinhamento de políticas DMARC: interpreta as etiquetas `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` e `ruf`, com suporte a alinhamento de domínio organizacional estrito e flexível e a funções personalizadas de extração do domínio organizacional
- Recortes de funcionalidades sob demanda: suporta os modos padrão `send` + `verify`, podendo habilitar apenas `send` ou apenas `verify`

## Demonstração de uso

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

  // 1. Exportação e restauração compactas de (p, q) para RSA-2048 e ciclo completo de assinatura e verificação DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ciclo completo de assinatura e verificação Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Máquina de estados progressiva para SPF sem IO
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

  // 4. Análise de políticas DMARC e determinação de alinhamento
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
