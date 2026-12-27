# mail_auth_core

Bibliothèque de primitives d'authentification par courrier, entièrement sans E/S, couvrant les machines à états progressives DKIM et SPF ainsi que l'analyse et l'alignement des politiques DMARC, sans dépendance aux expressions régulières ni à serde.

## Fonctionnalités principales

- Clés et signatures DKIM : prise en charge de RSA-2048-SHA256 et Ed25519-SHA256 ; une clé privée RSA peut être encodée de manière compacte sous forme de nombres premiers big-endian de 256 octets fixes `p || q`, avec restitution bidirectionnelle sans perte
- Normalisation et vérification DKIM : analyse de l'en-tête de signature sans aucune expression régulière, prise en charge de la normalisation `relaxed` et `simple` des en-têtes et du corps, restauration des en-têtes pliés, sélection ascendante des en-têtes dupliqués, ainsi que vérification à partir d'octets TXT ou de clé publique brute
- Machine à états progressive SPF : évaluation des mécanismes et modificateurs `v=spf1` sans E/S, avec application stricte d'un maximum de 10 requêtes DNS par mécanisme et d'un seuil de rupture après au plus 2 requêtes vides
- Analyse et alignement des politiques DMARC : analyse des balises `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` et `ruf`, prise en charge de l'alignement strict et souple des domaines organisationnels, ainsi que de fonctions personnalisées d'extraction des domaines organisationnels
- Sélection des fonctionnalités à la demande : par défaut, `send` et `verify` sont activés ; il est également possible d'activer uniquement `send` ou uniquement `verify`

## Exemples d'utilisation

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

  // 1. Exportation et restitution compactes de (p, q) pour RSA-2048, ainsi que cycle complet de signature et de vérification DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Cycle complet de signature et de vérification Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Machine à états progressive SPF sans E/S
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

  // 4. Analyse des politiques DMARC et détermination de l'alignement
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
