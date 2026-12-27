# mail_auth_core

Զուտ առանց IO-ի էլեկտրոնային փոստի հավաստագրման պրիմիտիվների գրադարան՝ ընդգրկելով DKIM, SPF քայլային վիճակային մեքենա և DMARC քաղաքականության վերլուծության ու համապատասխանեցման աշխատանքներ, առանց կանոնավոր արտահայտությունների և serde-ի կախվածության։

## Հիմնական հնարավորություններ

- DKIM բանալիներ և ստորագրություններ. աջակցում է RSA-2048-SHA256-ին և Ed25519-SHA256-ին. RSA-ի անձնական բանալին կարող է կոմպակտ կերպով կոդավորվել որպես ֆիքսված՝ 256 բայթի մեծ ծայրի `p || q` պարզ թիվ և երկկողմանիորեն՝ առանց կորուստների, վերականգնվել
- DKIM կանոնավորում և ստորագրության ստուգում. առանց կանոնավոր արտահայտությունների վերլուծում է ստորագրության գլխագիրը, աջակցում է `relaxed` և `simple` գլխագրերի ու մարմնի կանոնավորմանը, կոչկրտված գլխագրերի վերականգնմանը, ներքևից վերև՝ կրկնվող անուններով գլխագրերի ընտրությանը, ինչպես նաև TXT-ի և պրիմիտիվ հանրային բանալու բայթերով ստորագրության ստուգմանը
- SPF քայլային վիճակային մեքենա. առանց IO-ի գործարկում է `v=spf1` մեխանիզմները և մոդիֆիկատորների հաշվարկը՝ խստորեն կատարելով առավելագույնը 10 DNS մեխանիզմային հարցում և առավելագույնը 2 դատարկ հարցման դեպքում՝ կանխելով շարունակումը
- DMARC քաղաքականության վերլուծություն և համապատասխանեցում. վերլուծում է `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` պիտակները, աջակցում է կազմակերպության դոմենի խիստ և թուլ համապատասխանեցմանը, ինչպես նաև կազմակերպության դոմենի արտառոցման ցանկացած ֆունկցիային
- Հնարավորությունների ըստ պահանջի կրճատում. աջակցում է լռելյայն `send` + `verify` ռեժիմին, կարելի է նաև առանձին ակտիվացնել `send`-ը կամ `verify`-ը

## Օգտագործման ցուցադրում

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

  // 1. RSA-2048-ի կոմպակտ (p, q)-ի արտահանում, վերականգնում և DKIM-ի ստորագրման ու ստուգման երկկողմանի փոխանցում
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519-ի ստորագրման ու ստուգման երկկողմանի փոխանցում
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF-ի առանց IO-ի քայլային վիճակային մեքենա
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

  // 4. DMARC-ի քաղաքականության վերլուծություն և համապատասխանեցման որոշում
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
