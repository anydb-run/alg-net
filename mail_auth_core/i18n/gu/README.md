# mail_auth_core

શુદ્ધ IO-મુક્ત ઇમેઇલ પ્રમાણીકરણ પ્રાઇમિટિવ લાઇબ્રેરી, જે DKIM, SPF સ્ટેપિંગ સ્ટેટ મશીન અને DMARC પોલિસી પાર્સિંગ-અલાઇનમેન્ટને આવરી લે છે; રેગ્યુલર એક્સપ્રેશન અને serde પર નિર્ભર નથી.

## મુખ્ય ક્ષમતાઓ

- DKIM કી અને સિગ્નેચર: RSA-2048-SHA256 અને Ed25519-SHA256 સપોર્ટ; RSA પ્રાઇવેટ કીને સ્થિર 256-બાઇટ બિગ-એન્ડિયન પ્રાઇમ `p || q` તરીકે કોમ્પેક્ટ એન્કોડ કરી શકાય છે અને બંને દિશામાં વિનાનુકોટિ પુનઃપ્રાપ્તિ શક્ય
- DKIM કેનોનિકલાઇઝેશન અને સિગ્નેચર ચકાસણી: શૂન્ય-રેગ્યુલર-એક્સપ્રેશનથી સિગ્નેચર હેડર પાર્સિંગ, `relaxed` અને `simple` હેડર-બોડી કેનોનિકલાઇઝેશન, ફોલ્ડેડ હેડર પુનઃસ્થાપના, તળિયાથી ઉપરની દિશામાં ડુપ્લિકેટ હેડર પસંદગી અને TXT / મૂળ પબ્લિક કી બાઇટ્સ ચકાસણી સપોર્ટ
- SPF સ્ટેપિંગ સ્ટેટ મશીન: IO વિના `v=spf1` મિકેનિઝમ અને મોડિફાયર મૂલ્યાંકન, વધુમાં વધુ 10 DNS મિકેનિઝમ ક્વેરી અને વધુમાં વધુ 2 ખાલી-ક્વેરી ફ્યુઝ-આઉટની કડક અમલદારી
- DMARC પોલિસી પાર્સિંગ અને અલાઇનમેન્ટ: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` ટૅગ્સનું પાર્સિંગ; સ્ટ્રિક્ટ અને લૂઝ ઓર્ગેનાઇઝેશન-ડોમેન અલાઇનમેન્ટ તથા કસ્ટમ ઓર્ગેનાઇઝેશન-ડોમેન એક્સ્ટ્રેક્શન ફંક્શન સપોર્ટ
- જરૂરિયાત મુજબ ફીચર કાપકૂપ: ડિફૉલ્ટ `send` + `verify` સપોર્ટ; જરૂર પડે તો `send` અથવા `verify`ને વ્યક્તિગત રીતે સક્રિય કરી શકાય

## ઉપયોગનું પ્રદર્શન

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

  // 1. RSA-2048 કોમ્પેક્ટ (p, q) એક્સપોર્ટ-પુનઃપ્રાપ્તિ અને DKIM સિગ્ન-વેરિફાઇ રાઉન્ડટ્રિપ
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 સિગ્ન-વેરિફાઇ રાઉન્ડટ્રિપ
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF IO-મુક્ત સ્ટેપિંગ સ્ટેટ મશીન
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

  // 4. DMARC પોલિસી પાર્સિંગ અને અલાઇનમેન્ટ નિર્ણય
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
