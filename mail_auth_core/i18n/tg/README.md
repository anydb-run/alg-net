# mail_auth_core

Китоби аслии амалиёти асосии тасдиқи почтаи электронӣ бе ягон IO, ки функсияҳои DKIM, механизми ҳолатии қадам ба қадами SPF ва таҳлил ва мувофиқаткунии сиёсати DMARC-ро фаро мегирад, бе такя ба ифодаҳои муқаррарӣ ва serde.

## Имкониятҳои асосӣ

- Калид ва имзои DKIM: дастгирии RSA-2048-SHA256 ва Ed25519-SHA256; калиди хусусии RSA метавонад ба шакли фишурда ҳамчун маҷмуаи 256-байтаи калонэндози ададҳои аввалии `p || q` рамзгузорӣ шуда, ба таври дуҷониба бе талаф барқарор карда шавад
- Стандартизатсия ва санҷиши имзои DKIM: таҳлили сари имзо бе истифода аз ифодаҳои муқаррарӣ; дастгирии стандартсозии сар ва матни `relaxed` ва `simple`, барқарорсозии сарҳои хаттшуда, интихоби сари охирин дар сарҳои ҳамном аз поён ба боло ва санҷиши имзо бо TXT / байтҳои аслии калиди умумӣ
- Механизми ҳолатии қадам ба қадами SPF: иҷрои механизмҳои `v=spf1` ва арзёбии модификаторҳо бе ягон IO; риояи қатъии на бештар аз 10 ҷустуҷӯи механизми DNS ва маҳдудсозии на бештар аз 2 ҷустуҷӯи холӣ
- Таҳлил ва мувофиқаткунии сиёсати DMARC: таҳлили тегҳои `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` ва `ruf`; дастгирии мувофиқаткунии сахт ва лағжидаи домени созмонӣ ва функсияи фармоишии ҷудокунии домени созмонӣ
- Интихоби хусусиятҳо мутобиқи эҳтиёҷ: дастгирии пешфарзии `send` + `verify`; инчунин метавон танҳо `send` ё `verify`-ро фаъол кард

## Намунаи истифода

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

  // 1. Бароварди фишурда ва барқароркунии (p, q)-и RSA-2048 ва даврзани имзо/санҷиши DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Даврзани имзо/санҷиши Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Механизми ҳолатии қадам ба қадами SPF бе ягон IO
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

  // 4. Таҳлили сиёсати DMARC ва муайянкунии мувофиқаткунӣ
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
