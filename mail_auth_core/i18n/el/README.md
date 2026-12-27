# mail_auth_core

Βιβλιοθήκη πρωτογενών λειτουργιών πιστοποίησης email απολύτως χωρίς I/O, καλύπτει DKIM, βηματική μηχανή καταστάσεων SPF και ανάλυση-αντιστοίχιση πολιτικής DMARC, χωρίς εξάρτηση από κανονικές εκφράσεις και serde.

## Βασικές ικανότητες

- Κλειδιά και υπογραφές DKIM: υποστηρίζει RSA-2048-SHA256 και Ed25519-SHA256· το ιδιωτικό κλειδί RSA μπορεί να κωδικοποιηθεί συμπαγώς ως σταθερά 256 byte πρώτων σε big-endian `p || q` με ακέρωτη επαναφορά και από τις δύο κατευθύνσεις
- Κανονικοποίηση και επαλήθευση DKIM: ανάλυση κεφαλίδας υπογραφής χωρίς κανονικές εκφράσεις, υποστηρίζει κανονικοποίηση κεφαλίδας/σώματος `relaxed` και `simple`, επαναφορά συρραμμένων κεφαλίδων, επιλογή κεφαλίδων με διπλό όνομα από τα κάτω προς τα πάνω και επαλήθευση μέσω TXT / byte πρωτογενούς δημόσιου κλειδιού
- Βηματική μηχανή καταστάσεων SPF: εκτίμηση μηχανισμών `v=spf1` και τροποποιητών χωρίς I/O, με αυστηρό όριο 10 αναζητήσεων μηχανισμού DNS και 2 διακοπών κενών αναζητήσεων
- Ανάλυση και αντιστοίχιση πολιτικής DMARC: αναλύει ετικέτες `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`, υποστηρίζει αυστηρή και χαλαρή αντιστοίχιση οργανωτικού τομέα και προσαρμοσμένη συνάρτηση εξαγωγής οργανωτικού τομέα
- Επιλεκτική διαμόρφωση δυνατοτήτων: υποστηρίζει προεπιλεγμένες `send` + `verify`, επιτρέπει επίσης ενεργοποίηση μόνο `send` ή μόνο `verify`

## Παράδειγμα χρήσης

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

  // 1. Συμπαγής εξαγωγή και ανάκτηση (p, q) για RSA-2048 και πλήρης κύκλος υπογραφής/επαλήθευσης DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Πλήρης κύκλος υπογραφής/επαλήθευσης Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Βηματική μηχανή καταστάσεων SPF χωρίς I/O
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

  // 4. Ανάλυση πολιτικής DMARC και αντιστοίχιση
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
