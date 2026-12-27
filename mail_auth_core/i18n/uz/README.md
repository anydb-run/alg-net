# mail_auth_core

IO'siz pochta autentifikatsiyasi primitivlar kutubxonasi, DKIM, SPF qadamli holat mashinasi va DMARC siyosat tahlili moslashuvini qamrab oladi, regex va serde'ga tayanmaydi.

## Asosiy imkoniyatlar

- DKIM kalit va imzo: RSA-2048-SHA256 va Ed25519-SHA256 qo'llab-quvvatlanadi, RSA maxfiy kalit 256 baytlik katta-ketma-ket `p || q` ko'rinishida siqilgan kodlanadi va ikki tomonlama yo'qotmasisiz tiklanadi
- DKIM kanoniklash-tirish va imzo tekshirish: regex'siz imzo sarlavha tahlili, `relaxed` va `simple` sarlavha-jism kanoniklash-tirishini, qatlamlangan sarlavha tiklanishini, pastdan yuqoriga bir nomli sarlavha tanlash hamda TXT / asl ochiq kalit baytlari asosida imzo tekshirishini qo'llab-quvvatlaydi
- SPF qadamli holat mashinasi: IO'siz `v=spf1` mexanizmlari va modifikatorlarni baholashni ta'minlaydi, eng ko'p 10 marta DNS mexanizm so'rovi va eng ko'p 2 marta bo'sh so'rov to'xtatishini qat'iyan bajaradi
- DMARC siyosat tahlili va moslashuvi: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` teglarni tahlil qiladi, qattiq va bo'sh tashkiliy domen moslashuvi hamda maxsus tashkiliy domen ajratish funksiyasini qo'llab-quvvatlaydi
- Xususiyatlar talabga ko'ri moslashtiriladi: standart `send` + `verify` qo'llab-quvvatlanadi, `send` yoki `verify` ni alohida yoqish ham mumkin

## Ishlatish namunasi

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

  // 1. RSA-2048 siqilgan (p, q) eksport-tiklash va DKIM imzo tekshirish qaytarilmasi
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 imzo tekshirish qaytarilmasi
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO'siz qadamli holat mashinasi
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

  // 4. DMARC siyosat tahlili va moslashuv aniqlash
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
