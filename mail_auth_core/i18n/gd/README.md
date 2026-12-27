# mail_auth_core

Leabharlann phrìomh-chleachdaidhean dearbhaidh post-d gun IO, a' gabhail a-steach DKIM, inneal-staid cheum SPF agus mìneachadh is co-thaobhadh poileasaidh DMARC, gun eisimeileachd air reul-ghabhail no serde.

## Prìomh chomasan

- Iuchraichean is soidhnichean DKIM: a' toirt taic do RSA-2048-SHA256 agus Ed25519-SHA256; faodar iuchair phrìobhaideach RSA a chomharrachadh gu dlùth mar àireamhan prìomha mhòr-chlàr 256 bhait `p || q` agus aithris gun chall anns an dà thaobh
- Comharrachadh is dearbhadh DKIM: mìneachadh ceann-soidhne gun reul-ghabhail, a' toirt taic do chomharrachadh ceann is susbaint `relaxed` agus `simple`, ath-nuadhachadh cheannan fillte, taghadh ceannan le h-aon ainm bho bhun gu mullach, agus dearbhadh le TXT / baitichean iuchair phoblaich thùsail
- Inneal-staid cheum SPF: dràibheadh gun IO airson uidheamachd `v=spf1` agus luachadh modifadairean, a' cur an gnìomh gu teann suas ri 10 rannsachaidhean uidheamachd DNS agus suas ri 2 rannsachadh falamh mus tèid briseadh-sgithe
- Mìneachadh is co-thaobhadh poileasaidh DMARC: a' mìneachadh clàran `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` agus `ruf`, a' toirt taic do cho-thaobhadh raoin-eagrachaidh teann is leathain agus gnìomh sònraichte airson raon-eagrachaidh a tharraing
- Gan gearradh a rèir feumalachdan: a' toirt taic do `send` + `verify` mar roghainn àbhaisteach, agus faodar `send` no `verify` a chur an gnìomh fa leth cuideachd

## Demo cleachdaidh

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

  // 1. Àrach is ath-nuadhachadh dlùth (p, q) RSA-2048 agus turas a-steach is a-mach airson soidhnigeadh is dearbhadh DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Turas a-steach is a-mach airson soidhnigeadh is dearbhadh Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Inneal-staid cheum SPF gun IO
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

  // 4. Mìneachadh poileasaidh DMARC agus dearbhadh co-thaobhadh
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
