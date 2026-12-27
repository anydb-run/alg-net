# mail_auth_core

Kitava bingehîn a piştrastkirina e-nameyê ya bêyî tu IO, ku DKIM, makîneya rewşê ya gav-bi-gav a SPF û şîrkirina û hevahengkirina polîtîkaya DMARC dihewîne, na girêdayî îfadeyên regular an serde ye.

## Taybetmendiyên bingehîn

- Mifte û îmqeya DKIM: RSA-2048-SHA256 û Ed25519-SHA256 piştgirî dike; mifteya taybet a RSA dikare bi awayekî kompakt wekî du hejmarên serbest ên big-endian ên sabît 256 baytî `p || q` were kodkirin û bi awayekî dûjamatî bêyî windahî were vegerandin
- Standardkirin û piştrastkirina îmqeyê ya DKIM: sernivîsê îmqeyê bêyî rêgezên berfireh tê şîrkirin; standardkirina sernivîs û laşê `relaxed` û `simple`, vegerandina sernivîsên kurtkirî, hilbijartina sernivîsên bi navê wekhev ji jor ber bi jêr ve, û piştrastkirina bi TXT an bi baytên mifteya giştî ya orîjînal piştgirî dike
- Makîneya rewşê ya gav-bi-gav a SPF: mekanîzma û nirxandina modîfîkerên `v=spf1` bêyî IO dimeşîne; bi tundî herî zêde 10 lêpirsînên mekanîzma DNS û herî zêde 2 lêpirsînên vala ji bo qutkirinê ferz dike
- Şîrkirin û hevahengkirina polîtîkaya DMARC: etîketên `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` têne şîrkirin; hevahengkirina hişk û nerm a qada organîzasyonê û fonksiyona derxistina qada organîzasyonê ya taybet piştgirî dike
- Kêmkirina taybetmendiyan li gorî daxwazê: `send` + `verify`-a standard piştgirî dike; herwiha tenê `send` an tenê `verify` jî dikare bê çalak kirin

## Nîşandana bikaranînê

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

  // 1. Derxistin û vegerandina kompakt a (p, q) ya RSA-2048 û gera îmqe-piştrastkirina DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Gera îmqe-piştrastkirina Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Makîneya rewşê ya gav-bi-gav a SPF bêyî IO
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

  // 4. Şîrkirina polîtîkaya DMARC û diyarkirina hevahengiyê
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
