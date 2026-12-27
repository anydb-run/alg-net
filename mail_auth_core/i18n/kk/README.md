# mail_auth_core

ІО-операцияларсыз пошта аутентификациясының примитивтік кітапханасы; DKIM, SPF кезеңдік машинасы мен DMARC саясатын талдап сәйкестендіруді қамтиды, регулярлық өрнектерге және serde-ге сүйенбейді.

## Негізгі мүмкіндіктер

- DKIM кілттері мен қолтаңбалары: RSA-2048-SHA256 пен Ed25519-SHA256 алгоритмдерін қолдайды; RSA жеке кілтін 256 байттық тұрақты үлкен байт тәртібіндегі `p || q` форматында ықшам кодтап, екі бағытта да жоғалтусыз қалпына келтіруге болады
- DKIM канонызациясы мен қолтаңбаны тексеру: қолтаңба басын регулярсыз талдайды; `relaxed` және `simple` басы-дене канонызациясын, жиналған бастарды қалпына келтіруді, қайталанатын атаулы бастарды төменнен жоғары қарай таңдауды, сондай-ақ TXT немесе бастапқы ашық кілт байттары арқылы тексеруді қолдайды
- SPF кезеңдік машинасы: ІО-операцияларсыз `v=spf1` тетіктері мен модификаторларын есептейді; DNS арқылы ең көп дегенде 10 рет тетікті сұрауды және ең көп дегенде 2 бос сұраумен тоқтату шегін қатаң сақтайды
- DMARC саясатын талдау және сәйкестендіру: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` белгілерін талдайды; ұйым доменін қатаң да, жұмсақ та сәйкестендіруді және ұйым доменін алатын қосымша функцияны қолдайды
- Мүмкіндіктерді қажетіне қарай іріктеу: стандартты `send` + `verify` режимін қолдайды; сонымен қатар `send` немесе `verify` режимдерінің бірін ғана қосуға болады

## Қолдану мысалдары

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

  // 1. RSA-2048 үшін ықшамдалған (p, q) мәндерін шығару, қалпына келтіру және DKIM қолтаңбасын жасап-тексеру айналымы
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 қолтаңбасын жасап-тексеру айналымы
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF ІО-операцияларсыз кезеңдік машинасы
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

  // 4. DMARC саясатын талдау және сәйкестендіруді анықтау
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
