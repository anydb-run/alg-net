# mail_auth_core

IOсуз электрондук почта аутентификациясынын примитивдер китепканасы, DKIM, SPF кадамдык абал машинасы жана DMARC саясатын талдоо менен дал келтирүүнү камтыйт; регулярдуу туюнтмаларга жана serdeге көз каранды эмес.

## Негизги мүмкүнчүлүктөр

- DKIM ачкычтары жана кол тамгалары: RSA-2048-SHA256 жана Ed25519-SHA256 колдоого алынат; RSA жеке ачкычы туруктуу 256 байттык чоң эндирүүчү `p || q` форматында кыскача коддоло алып, эки багытта жоготусуз калыбына келтирилет
- DKIM каноникалдаштыруусу жана кол тамганы текшерүү: кол тамга баштыгын регулярдуу туюнтмаларсыз талдайт; `relaxed` жана `simple` баш-дене каноникалдаштыруусун, бүктөлгөн баштарды калыбына келтирүүнү, ылдыйдан жогору карай кайталанган баштарды тандоону жана TXT / түпнуска ачык ачкыч байттары менен текшерүүнү колдойт
- SPF кадамдык абал машинасы: IOсуз `v=spf1` механизмдерин жана модификаторлорду эсептейт; эң көп дегенде 10 DNS механизм сурамын жана эң көп дегенде 2 бош сурам чылуусун катуу аткарат
- DMARC саясатын талдоо жана дал келтирүү: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` белгилерин талдайт; катуу жана жеңил уюмдук домен дал келтирүүсүн, ошондой эле уюмдук доменди өзүнчө чыгаруу функциясын колдойт
- Мүнөздөмөлөрдү зарылдыкка жараша кыскартуу: демейки `send` + `verify` режимин колдойт; `send` же `verify` режимдеринин бирин өзүнчө активдештирүүгө болот

## Колдонуу мисалдары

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

  // 1. RSA-2048дин кыскача (p, q) форматын экспорттоо, калыбына келтирүү жана DKIM кол тамгасын коюу менен текшерүү
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 кол тамгасын коюу менен текшерүү
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPFтин IOсуз кадамдык абал машинасы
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

  // 4. DMARC саясатын талдоо жана дал келтирүүнү аныктоо
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
