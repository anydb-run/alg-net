# DNS-Paket-Formatkodierung und -dekodierung

Bibliothek zur Kodierung und Dekodierung von DNS-Paketen für `no_std`-Umgebungen, abhängig von `alloc`, ohne Abhängigkeit von `serde` und regulären Ausdrücken. Erfasst Nachrichtenheader, Frageabschnitte, Ressourceneinträge, Domänenkompression, Aufteilung überlanger Texte sowie TCP-Längenvorpräfix-Frames und beschränkt während der Dekodierung die Sprunganzahl und -richtung von Kompressionszeigern streng.

## Funktionen

- Vollständige Unterstützung von `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` sowie dem unbekannten Typ `Raw`
- Die Domänenkodierung nutzt eine integrierte Kompressionstabelle mit festem Stack-Speicher, ohne Heap-Hash-Tabelle, und deaktiviert gemäß RFC 2782 die Kompression für `SRV`-Zieldomänennamen
- Die Domänendekodierung erzwingt strikt vorwärtsgerichtete Kompressionszeiger und lehnt Rücksprünge, Selbstreferenzen, Schleifen, überschrittene Sprunglimits, zu lange Labels und zu lange vollständige Namen ab
- Überlange `TXT`-Einträge werden automatisch nach dem Zeichenabschnittslimit aufgeteilt und kodiert; bei der Dekodierung erfolgt eine verlustfreie Zusammenführung, was RSA-2048-Öffenschlüssel-Einträge direkt unterstützt
- `encode_with_limit` rollt bei Überschreitung des Limits unvollständige Einträge automatisch zurück, setzt das `TC`-Flag und aktualisiert die Abschnitzzählwerte
- Stellt `reverse_owner_key` für umgekehrte kleingeschriebene Schlüssel sowie `normalize_name` zur Normalisierung bereit, was sortierte Schlüssel-Wert-Speicherungen und das Zurückfallen auf Wildcard-Präfixe erleichtert
- Stellt `hinfo_rfc8482` zur unterstützten Konstruktion sowie die Kodierung und Dekodierung von TCP-Längenvorpräfix-Frames bereit

## Verwendung

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Domänenname normalisieren und umgekehrten Schlüssel erzeugen
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Antwort-Nachrichtenheader konstruieren
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Überlange TXT-Einträge automatisch aufteilen und kodieren, mit RFC 8482 HINFO und EDNS0 OPT
  let dkim = format!("v=DKIM1; k=rsa; p={}", "A".repeat(382));
  let msg = Message {
    header,
    question_li: vec![Question {
      name: owner.clone(),
      qtype: QType::A.code(),
      qclass: CLASS_IN,
    }],
    answer_li: vec![
      ResourceRecord {
        name: owner.clone(),
        rclass: CLASS_IN,
        ttl: 300,
        rdata: RData::A([93, 184, 216, 34]),
      },
      ResourceRecord {
        name: "default._domainkey.example.com".to_owned(),
        rclass: CLASS_IN,
        ttl: 300,
        rdata: RData::Txt(dkim.into_bytes()),
      },
      ResourceRecord {
        name: owner,
        rclass: CLASS_IN,
        ttl: 3600,
        rdata: hinfo_rfc8482(),
      },
    ],
    authority_li: Vec::new(),
    additional_li: vec![ResourceRecord::opt(
      EDNS_UDP_MAX,
      0x0000_8000,
      vec![EdnsOpt {
        code: 10,
        data: vec![1, 2, 3, 4],
      }],
    )],
  };

  // Kodierung, Dekodierung und TCP-Frame-Einbettung
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Paketlänge begrenzen und TC automatisch setzen
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Schnittstellenbeschreibung

### Pakete und Frames

- `Message::encode`: Kodiert ein vollständiges DNS-Paket und gibt ein Byte-Array zurück
- `Message::encode_with_limit`: Kodiert nach Byte-Limit; bei Überschreitung wird der aktuelle Eintrag zurückgerollt, `TC` gesetzt und nachfolgende Einträge abgeschnitten
- `Message::decode`: Überprüft Länge, Zeigersicherheit, Eintragsgrenzen der einzelnen Abschnitte sowie nachfolgende Bytes und dekodiert anschließend in eine `Message`
- `encode_tcp_frame`: Fügt ein Zweibyte-Big-Endian-Längenvorpräfix hinzu und lehnt leere sowie überlange Pakete ab
- `decode_tcp_frame_len`: Liest ein Zweibyte-Big-Endian-Längenvorpräfix und lehnt abgeschnittene Präfixe sowie null Länge ab
- `hinfo_rfc8482`: Konstruiert den `HINFO`-Eintrags-Payload mit `CPU` als `RFC8482` und leerem `OS`

### Domänen und Texte

- `normalize_name`: Überprüft die Länge von Labels und dem vollständigen Namen, entfernt einen einzelnen abschließenden Punkt und konvertiert in ASCII-Kleinschreibung; für die Root-Domäne wird ein leerer String zurückgegeben
- `reverse_owner_key`: Gibt die ASCII-K
- `encode_txt`: Zerlegt einen Byte-Slice beliebiger Länge in mehrere Längenpräfix-Charakterabschnitte und schreibt sie in den Puffer; leere Eingabe ergibt ein einzelnes Null-Byte
- `decode_txt`: Liest aufeinanderfolgende Charakterabschnitte und fügt sie verlustfrei zu einem Byte-Array zusammen

### Konstanten und Typen

- Protokollkonstanten: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` sowie die Flag-Bits des Nachrichten-Headers `FLAG_*`
- Enumerations-Typen: `QType`, `RCode`, `RData`, `Error`
- Strukturen: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
