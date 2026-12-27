# IPv6-/64-Präfixpool und zustandslose bidirektionale DNS-Hostnamencodec

`v6pool` stellt einen IPv6-/64-Präfix-Wertetyp bereit, unterstützt die Vermeidung reservierter Schnittstellenkennungen sowie deren deterministische Ableitung, die zuweisungsfreie bidirektionale Kodierung und Dekodierung von `ip6.arpa.` sowie die zustandslose Kodierung und Dekodierung von Forward-Confirmed Reverse-DNS-Hostnamen.

Selbst bei deaktiviertem `std` bleibt die Bibliothek in einer `no_std`-Umgebung mit aktiviertem `alloc` einsetzbar. Die Kernkodierung und -dekodierung sind weder von regulären Ausdrücken noch von Serialisierungsframeworks abhängig; für Hashing wird durchgehend [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) verwendet.

## Verwendung

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Aus einer Adresse ein /64-Präfix erzeugen und die Hostbits auf null setzen.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Gültige IPv6-Adresse"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Gültiges Netzwerksegment")
  );

  // Deterministische Ableitung einer nicht reservierten Schnittstellenkennung.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Bidirektionale Kodierung und Dekodierung von ip6.arpa. innerhalb eines Stack-Puffers durchführen.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Bidirektionaler Umschluss zwischen zustandslosen Forward- und Reverse-Hostnamen.
  let fqdn = encode_fcrdns(iid, "mx1", "example.com")?;
  assert_eq!(
    decode_fcrdns(&fqdn, "example.com"),
    Some(("mx1".into(), iid))
  );

  println!("addr={addr}");
  println!("arpa={arpa}");
  println!("fqdn={fqdn}");
  Ok(())
}
```

## Schnittstellenbeschreibung

### Prefix64

Speichert Netzwerkpräfixbytes in Big-Endian-Reihenfolge und unterstützt Konstruktion, Enthaltensprüfung und Adresszusammensetzung.

- `from_octets`: Konstruktion eines /64-Präfixes aus einem Array von Big-Endian-Bytes.
- `from_ipv6`: Extrahiert die oberen 64 Bit einer Adresse und maskiert die Hostbits.
- `octets`: Gibt das Präfix als Byte-Array zurück.
- `network`: Gibt die Basisadresse des Netzwerksegments mit auf null gesetzten Hostbits zurück.
- `contains`: Prüft, ob eine Adresse zum aktuellen /64-Präfix gehört.
- `compose`: Setzt Präfix und Schnittstellenkennung zu einer vollständigen IPv6-Adresse zusammen.

### Vermeidung reservierter Kennungen und Ableitung

- `is_reserved_iid`: Kennzeichnet die Anycast-Kennung `0` für Subnetzrouter, die Standardgateway-Kennung `1`, alle niedrigen Bits auf null, die in RFC 5453 reservierten Bereiche, die in RFC 2526 reservierten Subnetz-Anycast-Bereiche sowie die von IANA für Ethernet-EUI-64 reservierten Bereiche.
- `derive_iid`: Leitet aus einer Domänennummer und einer algebraischen Zahl mithilfe von `ihash::hash64` deterministisch eine nicht reservierte Schnittstellenkennung ab.
- `iid_from_seed`: Mappt einen beliebigen Seed deterministisch auf eine nicht reservierte Schnittstellenkennung.

### ip6.arpa.-Reverse-Domain

- `IP6_ARPA_MAX_LEN`: Feste Byte-Länge für standardmäßige, kleingeschriebene `ip6.arpa.`-Reverse-Domains.
- `encode_ip6_arpa`: Schreibt die kleingeschriebenen, umgekehrten Halbytes sowie das Suffix `.ip6.arpa.` in einen vom Aufrufer bereitgestellten Stack-Puffer, ohne Heap-Allokation.
- `decode_ip6_arpa`: Parselt die Domain `ip6.arpa` case-insensitiv, akzeptiert Domains mit oder ohne einen abschließenden Punkt und lehnt ungültige Zeichen, abweichende Halbytezahlen sowie falsche Suffixe ab.

### Zustandslose Hostnamencodec

Verwendet das Format `v6-<16-stellige kleingeschriebene Hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Überprüft die domainkonformen Zeichen, Nichtleerheit und Längenanforderungen von Labels sowie des Root-Domainnamens und gibt den normalisierten Hostnamen in Kleinschreibung aus.
- `decode_fcrdns`: Parselt den Hostnamen case-insensitiv und erlaubt einen abschließenden Punkt; nach Prüfung des Root-Domainnamens und der Labels werden das Hostlabel in Kleinschreibung und die Schnittstellenkennung zurückgegeben.
