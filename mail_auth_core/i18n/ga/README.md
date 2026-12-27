# mail_auth_core

Stiúrthóir purpríomhanna dearbhaithe ríomhphoist gan aon I/O, a dhéanann aird ar DKIM, meaisín stáit chéimeach SPF agus parsáil agus ailíniú polasacha DMARC, gan brath ar eiprchéid chunriúnaí ná ar serde.

## Príomhábhair

- Eochraí agus comhshainní DKIM: tacaíonn le RSA-2048-SHA256 agus Ed25519-SHA256; is féidir eochair phríobháideach RSA a chódáil go compánachach mar 256 bheایت seasta big-endian príomhshuimh `p || q` le hathchóiriú déphléasach gan caillteanas
- Normalú agus seiceáil shainne DKIM: parsáil ceann sainne gan eiprchéid chunriúnaí, tacaíonn le normalú ceann/comhaid `relaxed` agus `simple`, athleathnú ceann folaite, roghnú ceann athainmíoch ón mbun go barr, agus seiceáil shainne TXT / bheایت eochair phoiblí bhunaidh
- Meaisín stáit chéimeach SPF: tairseach gan I/O a dhrioptaíonn meicníochtaí agus modhnaithe `v=spf1`, le cur i gcumas docht go h-uaspaid 10 chuarda meicniúil DNS agus go h-uaspaid 2 chuarda foluigh scrioibh
- Parsáil agus ailíniú polasacha DMARC: parsáil na leideanna `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`, tacaíonn le hailíniú raon eagraíochta docht agus leathan agus feidhm easurtha raon eagraíochta sainaitheanta
- Rogha sainne de réir sainmhínithe: tacaíonn an túsathreabhadh `send` + `verify`, féadfaidh túsathreabhadh aonair a bheith ar `send` nó `verify` freisin

## Seomráil samplaí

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

  // 1. Easpórtáil (p, q) compánachach RSA-2048, athchóiriú agus seiceáil shainne DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Seiceáil shainne Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Meaisín stáit chéimeach SPF gan I/O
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

  // 4. Parsáil agus ailíniú polasacha DMARC agus cinneadh
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
