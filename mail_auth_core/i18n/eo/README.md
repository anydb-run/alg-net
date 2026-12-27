# mail_auth_core

Pure sen-I-O biblioteko de poŝtaŭtentaj primitivoj, kovranta DKIM, SPF-paŝan ŝtatmaŝinon kaj DMARC-politikan analizon kun kongrueco, sen regulaj esprimoj kaj serde.

## Ĉefaj kapabloj

- DKIM-ŝlosiloj kaj subskriboj: subtenas RSA-2048-SHA256 kaj Ed25519-SHA256; RSA-privata ŝlosilo povas esti kompakte kodita kiel fiksa 256-bajta grandend-a primnombra paro `p || q` kaj senperde duvoje rekonstruita
- DKIM-kanonigo kaj subskriboverigo: nula regula analizo de subskribaj kapoj; subtenas `relaxed` kaj `simple` kanonigon de kapoj kaj korpo, restaŭron de falĉitaj kapoj, malsupren-supren elekton de samnomaj kapoj, kaj subskriboverigon per TXT aŭ krudaj publikŝlosilaj bajtoj
- SPF-paŝa ŝtatmaŝino: sen-I-O antenado de `v=spf1`-mekanismoj kaj modifilaĵa evaluo, strikante maksimume 10 DNS-mekanisman serĉon kaj maksimume 2 malplenajn serĉojn antaŭ interrompo
- DMARC-politika analizo kaj kongrueco: analizo de etikedoj `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`; subtenas strikan kaj malstreĉan organizan domajnan kongruecon kaj propran funkcion por eltiri la organizan domajnon
- Laŭbezonaj funkcioj: subtenas la defaŭltan kombinaĵon `send` + `verify`, sed ankaŭ ebligas aparte aktivigi nur `send` aŭ nur `verify`

## Uzado-ekzemplo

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

  // 1. Kompakta (p, q) eksportado kaj rekonstruado de RSA-2048, kaj DKIM subskribo-veriga retiro
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 subskribo-veriga retiro
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF sen-I-O paŝa ŝtatmaŝino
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

  // 4. DMARC-politika analizo kaj kongrueca determino
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
