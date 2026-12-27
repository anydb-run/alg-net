# Übereinstimmung von Netzsegmenten für Dual-Stack-Adressen

`CidrNet` ordnet IPv4-Adressen, die in IPv6 gemappt sind, und nativen IPv4-Adressen derselben Adressfamilie zu. Bei der Konstruktion werden die Host-Bits gelöscht; bei wiederholten Überprüfungen müssen lediglich die Adressen normalisiert und die Masken verglichen werden. Weder die Analyse noch die Abfrage erfordern Speicherzuweisung.

## Verwendung

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Mit `parse` können Netzsegmente inklusive Präfixlänge gelesen werden; alternativ kann mit `new` eine Adresse zusammen mit der Präfixlänge übergeben werden. Die Präfixlänge der gemappten Adresse minus 96 muss innerhalb des IPv4-Bereichs liegen, andernfalls schlägt die Konstruktion fehl. `network` und `prefix` geben normalisierte Ergebnisse zurück.

`contains` normalisiert zunächst die zu prüfende Adresse und vergleicht sie anschließend mit dem Netzsegment derselben Adressfamilie. Daher enthalten auch die Standardnetzsegmente von nativem IPv6 keine gemappten Adressen. Protokollfelder, die die ursprüngliche Adressfamilie beibehalten sollen, müssen separat im Originalwert gespeichert werden.
