# mail_auth_core

தூய IO-இல்லா மின்னஞ்சல் சான்றிதழ் மூலப்பொருள் நூலகம்; DKIM, SPF படிநிலை நிலைப்பொறி மற்றும் DMARC கொள்கைப் பகுப்பாய்வு ஒத்திசைவை உள்ளடக்கியது; முறைசார் வெளிப்பாடுகள் அல்லது serde-ஐச் சார்ந்ததில்லை.

## முக்கியத் திறன்கள்

- DKIM சாவி மற்றும் கையொப்பம்: RSA-2048-SHA256 மற்றும் Ed25519-SHA256 ஆகியவற்றை ஆதரிக்கிறது; RSA தனிப்பட்ட சாவியை நிலையான 256 பைட்டு முன்னோடி எண் `p || q` ஆகச் சுருக்கமாகக் குறியாக்கி, இருதிசையிலும் இழப்பின்றி மீட்டெடுக்கலாம்
- DKIM வழக்கமாக்கல் மற்றும் கையொப்பச் சரிபார்ப்பு: முறைசார் வெளிப்பாடுகள் இல்லாமல் கையொப்பத் தலைப்பைப் பகுப்பாய்வு செய்கிறது; `relaxed` மற்றும் `simple` தலைப்பு-உள்ளடக்க வழக்கமாக்கல், மடிந்த தலைப்புகளை மீட்டமைத்தல், அடிமுதல் மேல்நோக்கி மீண்டும் தோன்றும் தலைப்புகளைத் தேர்ந்தெடுத்தல், TXT / மூலப் பொதுச் சாவி பைட்டுகள் மூலம் கையொப்பச் சரிபார்ப்பு ஆகியவற்றை ஆதரிக்கிறது
- SPF படிநிலை நிலைப்பொறி: IO-இல்லா முறையில் `v=spf1` வழிமுறைகள் மற்றும் மாற்றியமைப்பிகளின் மதிப்பீட்டை இயக்குகிறது; அதிகபட்சம் 10 DNS வழிமுறைக் கேள்விகள் மற்றும் அதிகபட்சம் 2 வெற்றுக் கேள்விகள் என்ற வரம்பைக் கடுமையாகப் பின்பற்றித் தடை செய்கிறது
- DMARC கொள்கைப் பகுப்பாய்வு மற்றும் ஒத்திசைவு: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` குறிப்புகளைப் பகுப்பாய்வு செய்கிறது; கடுமையான மற்றும் தளர்வான அமைப்புப் பகுதி ஒத்திசைவுகளையும், தனிப்பயனாக்கப்பட்ட அமைப்புப் பகுதி பிரித்தெடுப்புச் செயலிகளையும் ஆதரிக்கிறது
- தேவைக்கேற்ப அம்சங்களைக் குறைத்தல்: இயல்புநிலை `send` + `verify` ஆதரவுடன், `send` அல்லது `verify` ஆகியவற்றில் ஒன்றை மட்டும் தனியாக இயக்கவும் முடியும்

## பயன்பாட்டு விளக்கக்காட்சி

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

  // 1. RSA-2048 சுருக்கப்பட்ட (p, q) ஏற்றுதல்-மீட்டமைத்தல் மற்றும் DKIM கையொப்பச் சரிபார்ப்பின் இருபுறப் பயணம்
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 கையொப்பச் சரிபார்ப்பின் இருபுறப் பயணம்
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO-இல்லா படிநிலை நிலைப்பொறி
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

  // 4. DMARC கொள்கைப் பகுப்பாய்வு மற்றும் ஒத்திசைவுத் தீர்மானம்
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
