# mail_auth_core

ഐഒ-രഹിതമായ ഇമെയിൽ ആധികാരികതാ പ്രൈമറിവ് ലൈബ്രറി; DKIM, SPF സ്റ്റെപ്പ്-അടിസ്ഥാന സ്റ്റേറ്റ് മഷീൻ, DMARC നിലപാട് വിശകലനവും ഇണചേർക്കലും ഉൾപ്പെടുന്നു; റെഗുലർ എക്സ്പ്രഷനുകളോ serde-യോ ആശ്രയിക്കുന്നില്ല.

## പ്രധാന സവിശേഷതകൾ

- DKIM കീകളും സിഗ്നേച്ചറുകളും: RSA-2048-SHA256-ഉം Ed25519-SHA256-ഉം പിന്തുണയ്ക്കുന്നു; RSA വ്യക്തീകരണ കീകളെ സ്ഥിരം 256 ബൈറ്റ് ബിഗ്-എൻഡിയൻ അഭാജ്യ സംഖ്യകളായി `p || q` എന്ന നെബ്രിലായി ചേരിയായി കോഡ് ചെയ്യാവുന്നതായും ഇരുദിശയിലും നഷ്ടംകൂടാതെ തിരിച്ച് നേടാൻ കഴിയുന്നതായും
- DKIM നോർമലൈസേഷനും സിഗ്നേച്ചർ പരിശോധനയും: സിഗ്നേച്ചർ ഹെഡറുകൾ റെഗുലർ-എക്സ്പ്രഷൻ-രഹിതമായി വിശകലനം ചെയ്യുന്നു; `relaxed`-ഉം `simple`-ഉം ഹെഡർ/ബോഡി നോർമലൈസേഷൻ, ഫോൾഡഡ് ഹെഡർ പുനഃസംഗ്രഹണം, താഴ់ മുതൽ മുകളിലേക്ക് ആവർത ഹെഡർ തിരഞ്ഞെടുപ്പ്, TXT / മൂലം പബ്ലിക് കീ ബൈറ്റ് പരിശോധന എന്നിവ പിന്തുണയ്ക്കുന്നു
- SPF സ്റ്റെപ്പ്-അടിസ്ഥാന സ്റ്റേറ്റ് മഷീൻ: ഐഒ-രഹിതമായി `v=spf1` മെക്കാനിസങ്ങളും മോഡിഫയറുകളും പ്രവർത്തനപെടുത്തുന്നു; പരമാവധി 10 DNS മെക്കാനിസം ചോദ്യങ്ങളും പരമാവധി 2 ശൂന്യ-ചോദ്യ സർക്യിറ്റ് ബ്രേക്കുകളും കർശനമായി പാലിക്കുന്നു
- DMARC നിലപാട് വിശകലനവും ഇണചേർക്കലും: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` ടാഗുകൾ വിശകലനം ചെയ്യുന്നു; കർശന-ഉം ലാളിത-ഉം സംഘടനാ ഡൊമെയിൻ ഇണചേർക്കലും സ്വന്തം സംഘടനാ ഡൊമെയിൻ എക്സ്ട്രാക്ഷൻ ഫങ്ഷനുകളും പിന്തുണയ്ക്കുന്നു
- ആവശ്യം പ്രകാരമുള്ള ഫീച്ചർ ട്രിംമിംഗ്: ഡിഫോൾട്ട് `send` + `verify` പിന്തുണയ്ക്കുന്നു; `send`-ഉം `verify`-ഉം ഏകയായി സജീവമാക്കാനും കഴിയും

## ഉപയോഗ ഡെമോ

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

  // 1. RSA-2048 ചേരിയായ (p, q) എക്സ്പോർട്ട്/പുനഃസംഗ്രഹണവും DKIM സിഗ്ൻ/വെരിഫൈ റൗണ്ട്-ട്രിപ്പും
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 സിഗ്ൻ/വെരിഫൈ റൗണ്ട്-ട്രിപ്പ്
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF ഐഒ-രഹിതമായ സ്റ്റെപ്പ്-അടിസ്ഥാന സ്റ്റേറ്റ് മഷീൻ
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

  // 4. DMARC നിലപാട് വിശകലനവും ഇണചേർക്കൽ നിർണയവും
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
