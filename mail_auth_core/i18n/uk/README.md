# mail_auth_core

Бібліотека примітивів автентифікації пошти без I/O, що охоплює DKIM, крокову машину станів SPF і розбір з вирівнюванням політики DMARC, без залежності від регулярних виразів та serde.

## Основні можливості

- Ключі та підписи DKIM: підтримка RSA-2048-SHA256 і Ed25519-SHA256; приватний ключ RSA можна компактно закодувати у форматі фіксованих 256-байтових простих чисел big-endian `p || q` і без втрат відновити в обох напрямках
- Нормалізація та перевірка підписів DKIM: розбір заголовків підпису без регулярних виразів, підтримка нормалізації заголовків і тіла у режимах `relaxed` та `simple`, відновлення згорнутих заголовків, вибір заголовків із повторюваними іменами знизу вгору, а також перевірка підпису за записом TXT або вихідними байтами відкритого ключа
- Крокова машина станів SPF: без I/O керує механізмами `v=spf1` і обчисленням модифікаторів, суворо обмежує запити до DNS механізмами максимум 10 разами та застосовує переривання після максимум 2 порожніх запитів
- Розбір політики та вирівнювання DMARC: розбір тегів `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`, підтримка строгого та м'якого вирівнювання доменів організації й користувацьких функцій витягування домену організації
- Гнучке відсікання функціоналу: за замовчуванням підтримуються `send` + `verify`, але можна окремо увімкнути лише `send` або `verify`

## Приклади використання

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

  // 1. Компактне експортування та відновлення (p, q) для RSA-2048 і повний цикл підписування-перевірки DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Повний цикл підписування-перевірки Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Без I/O крокова машина станів SPF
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

  // 4. Розбір політики DMARC і визначення відповідності вирівнювання
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
