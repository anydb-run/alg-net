# mail_auth_core

IO эшләтмәгән почта аутентификациясе өчен примитивлар китапханәсе, DKIM, SPF адымлап эшләүче автоматы һәм DMARC сәясәтен анализлау белән туры килүне үз эченә ала; регуляр экспрессияләргә һәм serde-га бәйле түгел.

## Төп мөмкинлекләр

- DKIM ачкычлары һәм имзалары: RSA-2048-SHA256 һәм Ed25519-SHA256 ярдәм итә; RSA шәхси ачкычы 256 байтлы зур башлы рәвештә `p || q` буларак компакт кодлана һәм ике яклы югалтуларсыз торгызыла ала
- DKIM нормалаштыруы һәм имза тикшерүе: регуляр экспрессияләрсез имза башкаласын анализлый; `relaxed` һәм `simple` башкала-тән нормалаштыруын, бөкләнгән башкалаларны торгызуны, астан өскә кабатланган башкалаларны сайлауны, шулай ук TXT / чыганак ачык ачкыч байтлары буенча имза тикшерүен хуплый
- SPF адымлап эшләүче автоматы: `v=spf1` механизмнарын һәм модификаторларны IO эшләтмәгән рәвештә исәпли; иң күп 10 DNS механизмы соравы һәм иң күп 2 буш сорав белән чикләнгән сүндерү тәртибен катгый үтәй
- DMARC сәясәтен анализлау һәм туры килү: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` тамгаларын анализлый; катгый һәм йомшак оешма домены туры килүен, шулай ук оешма доменын үзгәртеп алу функцияләрен хуплый
- Характеристикаларны ихтыяҗ буенча киметү: стандарт `send` + `verify` режимын хуплый; `send` яки `verify` режимын аерым гына кабызырга да мөмкин

## Куллану мисалы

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

  // 1. RSA-2048 компакт (p, q) чыгару, торгызу һәм DKIM имзасын тикшерүнең тулы әйләнеш циклы
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 имзасын тикшерүнең тулы әйләнеш циклы
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF-ның IO эшләтмәгән адымлап эшләүче автоматы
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

  // 4. DMARC сәясәтен анализлау һәм туры килүне билгеләү
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
