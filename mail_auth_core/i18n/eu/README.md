# mail_auth_core

Liburutegi hau posta elektronikoko autentikazio-primitiben multzoa da, IOrik gabea; DKIM, SPFren urrats-automata eta DMARCren politika-analizia eta -batuketa barne hartzen ditu, adierazpen erregularren eta serde-ren menpe ez dago.

## Gaitasun nagusiak

- DKIM giltzak eta sinadurak: RSA-2048-SHA256 eta Ed25519-SHA256 onartzen ditu; RSAren giltza pribatua 256 byteko tamaina finkoko muturreko handiko zenbaki lehenen `p || q` gisa trinko kodetu eta bi noranzkoetan galera gabe berreskura daiteke
- DKIM normalizazioa eta sinaduren egiaztapena: sinadura-buruak adierazpen erregularrik gabe analizatzen ditu; `relaxed` eta `simple` buru- eta gorputz-normalizazioa, buru tolestuen berreskuratzea, izen berriztuen buruen behe-goranzko hautaketa eta TXT edo jatorrizko giltza publikoaren byteen sinaduren egiaztapena onartzen ditu
- SPFren urrats-automata: IOrik gabe gidatzen du `v=spf1` mekanismoen eta aldaileen ebaluazioa; gehienez 10 DNS mekanismo-eskerraldi eta gehienez 2 huts-eskerraldiko etena zorrotz betetzen du
- DMARC politiken analisia eta batuketa: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` eta `ruf` etiketak analizatzen ditu; erakunde-dominioren batuketa zorrotza eta malgua, baita erakunde-dominioren erauzketa-funtzio pertsonalizatuak ere onartzen ditu
- Ezaugarriak beharren arabera moztea: lehenetsita `send` + `verify` onartzen ditu; `send` edo `verify` bakarrik ere aktiba daiteke

## Erabilera-adibideak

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

  // 1. RSA-2048 trinkoaren (p, q) esportazioa, berreskuratzea eta DKIM sinaduraren bidaiaren egiaztapena
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 sinaduraren bidaiaren egiaztapena
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPFren IOrik gabeko urrats-automata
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

  // 4. DMARC politiken analisia eta batuketa-ebaluazioa
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
