# mail_auth_core

Biblioteka el. pašto autentifikavimo primityvių, veikiama be įvesties/išvesties, apimanti DKIM, SPF žingsninę būsenų mašiną ir DMARC politikos analizę bei atitikties tikrinimą, nepasitelkianti reguliariųjų išraiškų ar serde.

## Pagrindinės galimybės

- DKIM raktai ir parašai: palaikomi RSA-2048-SHA256 ir Ed25519-SHA256; RSA privatus raktas kompaktiškai užkoduojamas fiksuoto 256 baitų didžiojo galo pirminių skaičių formu `p || q` ir abipusiai atkuriamas be nuostolių
- DKIM normalizavimas ir parašo patikra: parašo antraštė analizuojama be reguliariųjų išraiškų, palaikomos `relaxed` ir `simple` antraščių bei kūno normalizavimo formos, sulankstytų antraščių atkūrimas, iš apačios į viršų parenkamos vienodo pavadinimo antraštės, taip pat TXT ir pirminio viešojo rakto baitų parašo patikra
- SPF žingsninė būsenų mašina: be įvesties/išvesties valdoma `v=spf1` mechanizmų ir modifikatorių vertinimo sistema, griežtai ribojama iki daugiausiai 10 DNS mechanizmų užklausų ir 2 tuščių užklausų, po kurių vykdymas nutraukiamas
- DMARC politikos analizė ir atitikties tikrinimas: analizuojami `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` ir `ruf` žymenys, palaikoma griežta ir laisva organizacijos domeno atitiktis bei pasirinktinė organizacijos domeno išskyrimo funkcija
- Savybių pasirinktinis apribojimas: numatytasis režimas – `send` + `verify`, tačiau galima atskirai įjungti tik `send` arba `verify`

## Naudojimo pavyzdžiai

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

  // 1. RSA-2048 kompaktiško (p, q) formato eksportavimas, atkūrimas ir DKIM parašo bei patikros ciklas
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 parašo ir patikros ciklas
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF be įvesties/išvesties žingsninė būsenų mašina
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

  // 4. DMARC politikos analizė ir atitikties nustatymas
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
