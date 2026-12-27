# mail_auth_core

Tamamen G/Ç'siz e-posta kimlik doğrulama temel ilkel kütüphanesi; DKIM, SPF adım durum makinesi ve DMARC politika ayrıştırma hizalamasını kapsar, düzenli ifadelere ve serde'ye bağımlı değildir.

## Temel yetenekler

- DKIM anahtarları ve imzaları: RSA-2048-SHA256 ve Ed25519-SHA256 desteklenir; RSA özel anahtarı sabit 256 baytlık büyük-endian asal sayı `p || q` olarak kompakt biçimde kodlanabilir ve iki yönlü kayıpsız olarak geri yüklenebilir
- DKIM normalleştirme ve imza doğrulama: İmza başlıklarını düzenli ifade kullanmadan ayrıştırır; `relaxed` ve `simple` başlık-gövde normalleştirmesini, katlanmış başlıkların geri yüklenmesini, alttan üste aynı adlı başlık seçimini ve TXT / ham açık anahtar baytlarıyla imza doğrulamasını destekler
- SPF adım durum makinesi: G/Ç olmadan `v=spf1` mekanizmalarını ve değiştiricilerini değerlendirir; en fazla 10 DNS mekanizma sorgusu ve en fazla 2 boş sorguda devre kesme kuralını sıkı biçimde uygular
- DMARC politika ayrıştırma ve hizalama: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` etiketlerini ayrıştırır; sıkı ve gevşek organizasyon alanı hizalamasını ve özel organizasyon alanı çıkarma işlevini destekler
- Özellikler ihtiyaca göre ayarlanabilir: Varsayılan olarak `send` + `verify` desteklenir; ayrıca `send` veya `verify` tek başına da etkinleştirilebilir

## Kullanım gösterimi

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

  // 1. RSA-2048 kompakt (p, q) dışa aktarma-geri yükleme ve DKIM imzalama-doğrulama gidiş-dönüşü
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 imzalama-doğrulama gidiş-dönüşü
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. G/Ç'siz SPF adım durum makinesi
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

  // 4. DMARC politika ayrıştırma ve hizalama tespiti
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
