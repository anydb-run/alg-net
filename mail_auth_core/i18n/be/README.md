# mail_auth_core

Бібліятэка прымітываў аўтэнтыфікацыі электроннай пошты, поўнасцю без IO, якая ўключае DKIM, пакавы станавы аўтамат SPF і аналіз і супамеркаванне палітык DMARC, без залежнасці ад рэгулярных выразоў і serde.

## Асноўныя магчымасці

- DKIM-ключы і подпісы: падтрымліваюцца RSA-2048-SHA256 і Ed25519-SHA256, RSA-прыватны ключ можна кампактна закампаляваць у фіксаваныя 256 байтаў простых лікаў у big-endian фармаце `p || q` з двухбаковым безстратавым аднаўленнем
- DKIM-нормалізацыя і праверка подпісу: аналіз загалоўкі подпісу без рэгулярных выразоў, падтрымка `relaxed` і `simple` нормалізацыі загалоўкоў і цела, аднаўленне складзеных загалоўкоў, выбар загалоўкоў з паўторнымі назвамі знізу ўгару, а таксама праверка подпісу па TXT / зыходных байтах публічнага ключа
- SPF-пакавы станавы аўтамат: прывядзенне механізмаў і мадыфікатараў `v=spf1` без IO, строгае выкананне абмежавання на не больш за 10 запытаў DNS-механізмаў і не больш за 2 пустыя запыты як абаронны разбівальнік
- DMARC-аналіз і супамеркаванне палітык: аналіз метак `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`, падтрымка строгага і лаўкага супамеркавання арганізацыйных даменаў і карыстацкіх функцый вылучэння арганізацыйнага дамена
- Абрэзванне функцый паводле патрэб: падтрымліваецца стандартны `send` + `verify`, магчыма таксама ўключэнне толькі `send` або толькі `verify`

## Дэманстрацыя выкарыстання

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

  // 1. Кампактнае экспартаванне і аднаўленне (p, q) для RSA-2048 і DKIM-падпісанне і праверка туды-назад
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519-падпісанне і праверка туды-назад
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF-пакавы станавы аўтамат без IO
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

  // 4. DMARC-аналіз і супамеркаванне палітык
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
