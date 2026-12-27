# mail_auth_core

Pustaka primitif autentikasi email murni tanpa IO, mencakup DKIM, mesin status bertahap SPF, serta analisis dan penyelarasan kebijakan DMARC, tanpa bergantung pada ekspresi reguler maupun serde.

## Kemampuan inti

- Kunci dan tanda tangan DKIM: Mendukung RSA-2048-SHA256 dan Ed25519-SHA256; kunci privat RSA dapat dikodekan secara ringkas menjadi bilangan prima big-endian berukuran tetap 256 byte `p || q` dan dipulihkan secara dua arah tanpa kehilangan data
- Kanonisasi dan verifikasi DKIM: Mengurai header tanda tangan tanpa ekspresi reguler, mendukung kanonisasi header dan badan `relaxed` serta `simple`, pemulihan header terlipat, pemilihan header duplikat dari bawah ke atas, serta verifikasi via TXT/byte kunci publik mentah
- Mesin status bertahap SPF: Mendorong evaluasi mekanisme `v=spf1` dan modifier tanpa IO, secara ketat membatasi maksimal 10 kueri mekanisme DNS dan memutus eksekusi jika tercapai maksimal 2 kueri kosong
- Analisis dan penyelarasan kebijakan DMARC: Mengurai label `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, dan `ruf`, mendukung penyelarasan domain organisasi secara ketat maupun longgar, serta fungsi ekstraksi domain organisasi kustom
- Penyesuaian fitur sesuai kebutuhan: Mendukung `send` + `verify` sebagai default, atau dapat mengaktifkan `send` maupun `verify` secara terpisah

## Contoh penggunaan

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

  // 1. Ekspor-pemulihan ringkas (p, q) RSA-2048 serta uji coba tandatangan-verifikasi DKIM bolak-balik
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Uji coba tandatangan-verifikasi Ed25519 bolak-balik
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Mesin status bertahap SPF tanpa IO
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

  // 4. Analisis kebijakan DMARC dan penentuan penyelarasan
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
