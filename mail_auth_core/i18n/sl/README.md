# mail_auth_core

Knjižnica e-poštnih avtentikacijskih primitivov brez vhodno-izhodnih operacij, ki zajema DKIM, koračni stanjski stroj SPF ter razčlenjevanje in usklajevanje politik DMARC, brez odvisnosti od regularnih izrazov in serde.

## Ključne zmogljivosti

- Ključi in podpisi DKIM: podpira RSA-2048-SHA256 in Ed25519-SHA256, zasebni ključ RSA je mogoče kompaktno kodirati kot fiksno 256-bajtno veliki-endianski praštevili `p || q` in ga dvosmerno obnoviti brez izgub
- Normalizacija in preverjanje podpisa DKIM: razčlenjevanje glavnika s podpisom brez regularnih izrazov, podpora normalizaciji glavnika in telesa v načinih `relaxed` in `simple`, obnovitev zvitih glavnikov, izbira enakih glavnikov od spodaj navzgor ter preverjanje podpisa s TXT-jem ali izvirnimi bajti javnega ključa
- Koračni stanjski stroj SPF: poganjanje mehanizma `v=spf1` in ovrednotenje modifikatorjev brez vhodno-izhodnih operacij, strogo omejeno na največ 10 poizvedb DNS za mehanizme in največ 2 prekinitij zaradi praznih poizvedb
- Razčlenjevanje politik DMARC in usklajevanje: razčlenjuje oznake `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` in `ruf`, podpira strogo in prošno usklajevanje organizacijskih domen ter omogoča lastno funkcijo za izločanje organizacijskih domen
- Prilagodljiva izbira funkcij: privzeto podpira `send` + `verify`, mogoče pa je posamično omogočiti le `send` ali le `verify`

## Primer uporabe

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

  // 1. Kompaktno izpeljavo in obnovitev RSA-2048 (p, q) ter krog podpisa in preverjanja DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Krog podpisa in preverjanja Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Vhodno-izhodno neodvisen koračni stanjski stroj SPF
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

  // 4. Razčlenjevanje politik DMARC in ugotavljanje usklajenosti
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
