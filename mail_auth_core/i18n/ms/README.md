# mail_auth_core

Pustaka primitif pengesahan e-mel tulen tanpa IO, merangkumi DKIM, mesin keadaan langkah demi langkah SPF, serta analisis dan penjajaran dasar DMARC, tanpa bergantung pada ungkapan nalar atau serde.

## Keupayaan teras

- Kunci dan tandatangan DKIM: menyokong RSA-2048-SHA256 dan Ed25519-SHA256; kunci peribadi RSA boleh dikodkan secara padat sebagai pasangan nombor perdana big-endian tetap 256 bait `p || q` dan dipulihkan secara dua hala tanpa kehilangan
- Penormalan dan pengesahan tandatangan DKIM: mengurai pengepala tandatangan tanpa ungkapan nalar; menyokong penormalan pengepala dan badan `relaxed` serta `simple`, pemulihan pengepala yang digulung, pemilihan pengepala nama duplikat dari bawah ke atas, serta pengesahan melalui TXT / bait kunci awam mentah
- Mesin keadaan langkah demi langkah SPF: memacu mekanisme `v=spf1` dan penilaian pengubah suai tanpa IO, dengan tegas mengehadkan kepada maksimum 10 pertanyaan mekanisme DNS dan maksimum 2 pertanyaan kosong sebelum memutuskan sambungan
- Analisis dan penjajaran dasar DMARC: mengurai label `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` dan `ruf`; menyokong penjajaran domain organisasi secara ketat dan longgar serta fungsi pengekstrakan domain organisasi tersuai
- Pemotongan ciri mengikut keperluan: menyokong `send` + `verify` secara lalai, atau boleh mengaktifkan `send` atau `verify` secara berasingan

## Demonstrasi penggunaan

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

  // 1. Eksport dan pemulihan padat (p, q) RSA-2048 serta pusingan balik tandatangan dan pengesahan DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Pusingan balik tandatangan dan pengesahan Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Mesin keadaan langkah demi langkah SPF tanpa IO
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

  // 4. Analisis dasar DMARC dan penentuan penjajaran
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
