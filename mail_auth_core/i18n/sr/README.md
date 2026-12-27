# mail_auth_core

Библиотека примитива аутентификације е-поште без улазно-излазног рада, која обухвата DKIM, SPF стајн-машину по корак и анализу и усклађивање политика DMARC-а, без осланања на регуларне изразе и serde.

## Основне могућности

- DKIM кључеви и потписи: подржава RSA-2048-SHA256 и Ed25519-SHA256; RSA приватни кључ може се компактно кодирати у фиксном 256-бајтном big-endian запису простих бројева `p || q` и без губитака се обрнуто вратити у првобитни облик
- DKIM нормализација и верификација потписа: парсира заглавље потписа без регуларних израза, подржава нормализацију заглавља и тела по правилима `relaxed` и `simple`, враћање склоњених заглавља, избор дуплираних заглавља одоздо нагоре, као и верификацију помоћу TXT записа или сирових бајтова јавног кључа
- SPF стајн-машина по корак: без улазно-излазног рада покреће механизме `v=spf1` и оцењује модификаторе, строго ограничавајући претраге DNS механизма на највише 10 и празне претраге на највише 2 пре прекида
- Анализа политика DMARC-а и усклађивање: парсира ознаке `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` и `ruf`, подржава строго и благо усклађивање организационих домена, као и функције за издвајање произвољних организационих домена
- Прилагодљивост функција по потреби: подразумевано подржава `send` + `verify`, а могу се засебно омогућити само `send` или само `verify`

## Пример употребе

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

  // 1. Извођење и враћање компактног RSA-2048 записа (p, q), као и двосмерна DKIM верификација потписа
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Двосмерна верификација потписа помоћу Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF стајн-машина без улазно-излазног рада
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

  // 4. Анализа политика DMARC-а и одређивање усклађености
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
