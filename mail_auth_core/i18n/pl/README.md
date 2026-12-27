# mail_auth_core

Biblioteka prymitywów uwierzytelniania poczty e-mail bez żadnego I/O, obejmująca maszyny stanów krok po kroku dla DKIM i SPF oraz analizę i dopasowanie polityk DMARC, bez zależności od wyrażeń regularnych i serde.

## Kluczowe możliwości

- Klucze i podpisy DKIM: Obsługa RSA-2048-SHA256 oraz Ed25519-SHA256; prywatne klucze RSA można zwarcie zakodować jako stałe, 256-bajtowe liczby pierwsze w formacie big-endian `p || q`, a następnie bezstratnie odtworzyć w obie strony.
- Normalizacja i weryfikacja podpisów DKIM: Analiza nagłówka podpisu bez użycia wyrażeń regularnych; obsługa normalizacji nagłówka i treści w trybach `relaxed` oraz `simple`, przywracanie zwijanych nagłówków, wybór nagłówków o tej samej nazwie od dołu do góry oraz weryfikacja podpisu na podstawie TXT lub surowych bajtów klucza publicznego.
- Maszyna stanów krok po kroku SPF: Napędzane bez I/O mechanizmy `v=spf1` i ewaluacja modyfikatorów; ścisłe przestrzeganie limitu 10 zapytań DNS do mechanizmów oraz maksymalnie 2 zapytań pustych przed przerwaniem.
- Analiza i dopasowanie polityk DMARC: Analiza tagów `p`, `sp`, `adkim`, `aspf`, `pct`, `rua` i `ruf`; obsługa ścisłego i luźnego dopasowania domen organizacyjnych oraz niestandardowych funkcji ekstrakcji domen organizacyjnych.
- Elastyczne wycinanie funkcjonalności: Domyślnie obsługiwane są `send` + `verify`; można również włączyć osobno `send` lub `verify`.

## Przykłady użycia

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

  // 1. Zwarty eksport i odtwarzanie (p, q) dla RSA-2048 oraz pełny cykl podpisywania i weryfikacji DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Pełny cykl podpisywania i weryfikacji Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Maszyna stanów krok po kroku SPF bez I/O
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

  // 4. Analiza polityki DMARC i ocena dopasowania
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
