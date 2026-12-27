# mail_auth_core

სრულიად IO-გამოუყენებელი ელექტრონული ფოსტის ავტენტიფიკაციის პრიმიტივების ბიბლიოთეკა, რომელიც მოიცავს DKIM-ს, SPF-ის სტეპურ მდგომარეობათა ავტომატს და DMARC-ის პოლიტიკის ანალიზსა და მისადაგებას, რეგულარული გამოთქმებისა და serde-ის გარეშე.

## ძირითადი შესაძლებლობები

- DKIM-ის გასაღები და ხელმოწერა: მხარს უჭერს RSA-2048-SHA256-სა და Ed25519-SHA256-ს; RSA-ის კერძო გასაღები შეიძლება კომპაქტურად კოდირდეს მუდმივი 256-ბაიტიანი დიდი-ბოლოით წარმოდგენილ მარტივ რიცხვებად `p || q` და ორმხრივად, ზიანის გარეშე აღდგეს
- DKIM-ის კანონიერება და ხელმოწერის შემოწმება: ხელმოწერის თავსართის ნულოვანი რეგულარული გამოთქმით ანალიზი; მხარს უჭერს `relaxed` და `simple` თავსართისა და სხეულის კანონიერებას, დაშლილი თავსართების აღდგენას, ქვედადან ზემოთ სახელებიანი თავსართების შერჩევას, აგრეთვე TXT / პირველადი საჯარო გასაღების ბაიტებზე დაფუძნებულ შემოწმებას
- SPF-ის სტეპური მდგომარეობათა ავტომატი: IO-გამოუყენებელი `v=spf1` მექანიზმისა და მოდიფიკატორების შეფასების წამოძღოლა; მკაცრად იზღუდავს DNS-ის მექანიზმებზე მაქსიმუმ 10 მოთხოვნას და მაქსიმუმ 2 ცარიელი მოთხოვნის შემთხვევაში აჩერებს შესრულებას
- DMARC-ის პოლიტიკის ანალიზი და მისადაგება: აანალიზებს `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` და `ruf` ტეგებს; მხარს უჭერს მკაცრ და მოდუნებულ ორგანიზაციულ დომენურ მისადაგებას, აგრეთვე ორგანიზაციული დომენის ამოსაღებად მორგებულ ფუნქციებს
- მახასიათებლების საჭიროებისამებრ შემცირება: მუდმივად მხარს უჭერს `send` + `verify`-ს, თუმცა შეიძლება ცალკე გააქტიურდეს მხოლოდ `send` ან მხოლოდ `verify`

## გამოყენების მაგალითი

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

  // 1. RSA-2048-ის კომპაქტური (p, q)-ის ექსპორტირება, აღდგენა და DKIM-ის ხელმოწერის შემოწმების სრული ციკლი
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519-ის ხელმოწერის შემოწმების სრული ციკლი
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF-ის IO-გამოუყენებელი სტეპური მდგომარეობათა ავტომატი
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

  // 4. DMARC-ის პოლიტიკის ანალიზი და მისადაგების შეფასება
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
