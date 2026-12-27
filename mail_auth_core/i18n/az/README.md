# mail_auth_core

Tamamilə IO-suz e-poçt autentifikasiyası primitivləri kitabxanası; DKIM, SPF addım-maşını və DMARC siyasət emalı ilə uyğunlaşdırmanı əhatə edir, regular ifadələrdən və serde-dən asılı deyil.

## Əsas imkanlar

- DKIM açarları və imzalar: RSA-2048-SHA256 və Ed25519-SHA256 dəstəklənir; RSA şəxsi açarı sabit 256 baytlıq böyük-sonlu `p || q` formatında yığcam kodlaşdırıla və iki istiqamətdə itki olmadan bərpa edilə bilər
- DKIM normalizasiyası və imza yoxlaması: İmza başlığını regular ifadələr olmadan emal edir; `relaxed` və `simple` başlıq-bədən normalizasiyasını, qatlanan başlıqların bərpasını, aşağıdan yuxarıya doğru eyni adlı başlıqların seçilməsini, həmçinin TXT / ilkin açıq açar baytları üzrə imza yoxlamasını dəstəkləyir
- SPF addım-maşını: IO-suz şəkildə `v=spf1` mexanizmlərinin və modifikatorların hesablanmasını idarə edir; ən çox 10 DNS mexanizm sorğusu və ən çox 2 boş sorğu ilə fasilə qaydasını ciddi tətbiq edir
- DMARC siyasət emalı və uyğunlaşdırması: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` etiketlərini emal edir; ciddi və yumşaq təşkilat domenləri üzrə uyğunlaşdırmanı, həmçinin xüsusi təşkilat domenini çıxarma funksiyasını dəstəkləyir
- Xüsusiyyətlərin ehtiyaca görə seçilməsi: Standart `send` + `verify` dəstəklənir; ayrıca yalnız `send` və ya `verify` aktivləşdirilə bilər

## İstifadə nümunələri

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

  // 1. RSA-2048-in yığcam (p, q) formasında çıxarılması, bərpası və DKIM imza-dövranı
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 imza-dövranı
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF-in IO-suz addım-maşını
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

  // 4. DMARC siyasətinin emalı və uyğunlaşdırma qərarı
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
