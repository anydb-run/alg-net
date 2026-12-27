# mail_auth_core

ପୂର୍ଣ୍ଣ ଭାବେ IO-ରହିତ ଇମେଲ୍ ପ୍ରମାଣୀକରଣ ପ୍ରାଇମିଟିଭ୍ ଲାଇବ୍ରେରି, ଯାହା DKIM, SPF ଷ୍ଟେପ୍-ବାଇ-ଷ୍ଟେପ୍ ଷ୍ଟେଟ୍ ମେସିନ୍ ଏବଂ DMARC ନୀତି ବିଶ୍ଳେଷଣ ଓ ସଂରେଖଣକୁ ଅନ୍ତର୍ଭୁକ୍ତ କରେ; ରେଗୁଲାର୍ ଏକ୍ସପ୍ରେସନ୍ ଓ serde ଉପରେ ନିର୍ଭର କରେ ନାହିଁ।

## ମୁଖ୍ୟ କ୍ଷମତା

- DKIM କୀ ଓ ସାଇନେଚର୍: RSA-2048-SHA256 ଏବଂ Ed25519-SHA256କୁ ସମର୍ଥନ କରେ; RSA ଘାତକୀୟ କୀକୁ ସ୍ଥିର 256 ବାଇଟ୍ ବିଶିଷ୍ଟ ବଡ଼-ଅନ୍ତ ପ୍ରାଇମ୍ `p || q` ଭାବେ ସଂକୁଚିତ ଏନ୍‌କୋଡ୍ କରାଯାଇପାରେ ଏବଂ ଦୁଇଦିଗରେ କୌଣସି କ୍ଷତି ବିନା ପୁନରୁଦ୍ଧାର କରାଯାଇପାରେ
- DKIM କ୍ୟାନୋନିକାଲାଇଜେସନ୍ ଓ ସାଇନେଚର୍ ଯାଞ୍ଚ: କୌଣସି ରେଗୁଲାର୍ ଏକ୍ସପ୍ରେସନ୍ ବିନା ସାଇନେଚର୍ ହେଡର୍ ପାର୍ସ କରେ; `relaxed` ଓ `simple` ହେଡର୍-ବଡି କ୍ୟାନୋନିକାଲାଇଜେସନ୍, ଫୋଲ୍ଡ କରାଯାଇଥିବା ହେଡର୍ ପୁନରୁଦ୍ଧାର, ତଳରୁ ଉପରକୁ ପୁନରାବୃତ୍ତ ହେଡର୍ ଚୟନ ଏବଂ TXT / ମୂଳ ପବ୍ଲିକ୍ କୀ ବାଇଟ୍ ଯାଞ୍ଚକୁ ସମର୍ଥନ କରେ
- SPF ଷ୍ଟେପ୍-ବାଇ-ଷ୍ଟେପ୍ ଷ୍ଟେଟ୍ ମେସିନ୍: IO-ରହିତ ଭାବେ `v=spf1` ମେକାନିଜମ୍ ଓ ମଡିଫାୟର୍ ମୂଲ୍ୟାୟନକୁ ଚାଳନା କରେ; ସର୍ବାଧିକ 10ଟି DNS ମେକାନିଜମ୍ କ୍ୱେରି ଏବଂ ସର୍ବାଧିକ 2ଟି ଖାଲି କ୍ୱେରି ସୀମାକୁ କଠୋର ଭାବେ ପାଳନ କରେ
- DMARC ନୀତି ବିଶ୍ଳେଷଣ ଓ ସଂରେଖଣ: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` ଟ୍ୟାଗ୍‌ଗୁଡ଼ିକୁ ପାର୍ସ କରେ; କଠୋର ଓ ଶିଥିଳ ସଂଗଠନ ଡୋମେନ୍ ସଂରେଖଣ ଏବଂ କଷ୍ଟମ୍ ସଂଗଠନ ଡୋମେନ୍ ଏକ୍ସଟ୍ରାକ୍ସନ୍ ଫଙ୍କସନ୍‌କୁ ସମର୍ଥନ କରେ
- ଆବଶ୍ୟକତା ଅନୁସାରେ ବୈଶିଷ୍ଟ୍ୟ କାଟ୍‌ଅଫ୍: ଡିଫଲ୍ଟ `send` + `verify`କୁ ସମର୍ଥନ କରେ; `send` କିମ୍ବା `verify`କୁ ଅଲଗା ଭାବେ ମଧ୍ୟ ସକ୍ରିୟ କରାଯାଇପାରେ

## ବ୍ୟବହାର ପ୍ରଦର୍ଶନ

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

  // 1. RSA-2048 ସଂକୁଚିତ (p, q) ଏକ୍ସପୋର୍ଟ୍-ପୁନରୁଦ୍ଧାର ଏବଂ DKIM ସାଇନ୍-ଚେକ୍ ରାଉଣ୍ଡ-ଟ୍ରିପ୍
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 ସାଇନ୍-ଚେକ୍ ରାଉଣ୍ଡ-ଟ୍ରିପ୍
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO-ରହିତ ଷ୍ଟେପ୍-ବାଇ-ଷ୍ଟେପ୍ ଷ୍ଟେଟ୍ ମେସିନ୍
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

  // 4. DMARC ନୀତି ବିଶ୍ଳେଷଣ ଓ ସଂରେଖଣ ନିର୍ଣ୍ଣୟ
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
