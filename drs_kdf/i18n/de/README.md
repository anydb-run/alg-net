# drs_kdf

Speicherintensive Passwort-Hash-Bibliothek auf der Basis hybrider robuster Tiefen- und Bit-Inversionsgraphen; verwendet eine zweidimensionale BlaMka-Rundenfunktion mit binärer Ausgabe fester Länge (inkl. Salt) und bietet über [fearless_simd](https://crates.io/crates/fearless_simd) plattformübergreifende, sichere Vektorbeschleunigung.

## Funktionen

- Deterministischer Einzelthread-Speichergraph: Die erste Runde verwendet rein datenunabhängige Kanten aus robusten Tiefen- und Bit-Inversionsgraphen, um zeitbasierte Seitenkanalattacken über gemeinsam genutzte Caches bei mehreren Mandanten zu vermeiden.
- Abwägung gegen spezialisierte Hardware: Die Standard-Mischstufe führt ab der zweiten Runde datenabhängige Speicherzugriffe ein; optional ist eine rein datenunabhängige Stufe für alle Runden verfügbar.
- Binäre Kodierung fester Länge: Die Ausgabe umfasst stets 49 Byte in folgender Reihenfolge: Versionsnummer, zufälliger Salt, Prüfsummen-Hash.
- Wiederverwendung und automatische Löschung: Ein generischer Arbeitspuffer wird bereitgestellt, der beim Verlassen des Gültigkeitsbereichs oder bei explizitem Aufruf wortweise volatil gelöscht wird.
- Konstantzeit-Prüfung: Unbekannte Versionsnummern werden direkt abgelehnt; der Hash-Vergleich erfolgt per schrittweiser XOR-Akkumulation pro Byte.

## Ausgabeaufbau

- Offset 0: Versionsbyte, bildet die Anzahl der zur Kompilierzeit festgelegten Blöcke und die Rundenstufe ab.
- Offset 1 bis 17: Zufälliger Salt, erzeugt über eine sichere Zufallsquelle des Betriebssystems.
- Offset 17 bis 49: Abgeleiteter Prüfsummen-Hash, extrahiert aus dem variablen Ausgabe-Hash von [blake2](https://crates.io/crates/blake2).

## Parameterstufen

- `VER_V1`: Standard-Mischstufe, 4 MiB Speicher, drei Iterationsrunden.
- `VER_V2`: Hochsensitive Mischstufe, 16 MiB Speicher, drei Iterationsrunden.
- `VER_V1_IMHF`: Rein datenunabhängige Stufe für alle Runden, 4 MiB Speicher, drei Iterationsrunden.

## Anwendungsbeispiel

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Hash mit Standardstufe und systemeigenem zufälligem Salt berechnen
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Rein datenunabhängige Stufe für alle Runden verwenden
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Hash und Prüfung unter Wiederverwendung des automatisch gelöschten Arbeitspuffers ausführen
  let salt = [7u8; SALT_LEN];
  let mut scratch = Scratch::<4096>::new();
  let reused = hash_with_scratch(password, VER_V1, salt, &mut scratch)?;
  assert!(verify_with_scratch(password, &reused, &mut scratch));
  scratch.zeroize();

  println!(
    "ver={} len={} verify={} rehash_to_v2={}",
    encoded[0],
    encoded.len(),
    verify(password, &encoded),
    needs_rehash(&encoded, VER_V2),
  );
  Ok(())
}
```

## Schnittstellenbeschreibung

- `hash`: Erzeugt einen Passwort-Hash fester Länge mit Standardstufe und zufälligem Salt.
- `hash_with_ver`: Gibt eine Versionsstufe vor und erzeugt einen zufälligen Salt.
- `hash_with_ver_salt`: Gibt eine Versionsstufe sowie einen externen Salt vor und liefert ein deterministisches Ergebnis.
- `hash_with_scratch`: Berechnet den Hash unter Wiederverwendung eines vom Aufrufer bereitgestellten Arbeitspuffers.
- `verify`: Prüft das Passwort gegen den kodierten Hash in konstanter Zeit; bei unbekannter Version wird false zurückgegeben.
- `verify_with_scratch`: Führt die Konstantzeit-Prüfung unter Wiederverwendung eines Arbeitspuffers durch; bei nicht übereinstimmenden Stufen wird false zurückgegeben.
- `needs_rehash`: Gibt true zurück, wenn die kodierte Version nicht mit der Zielstufe übereinstimmt oder unbekannt ist.
- `Scratch`: Generische Speicher-Matrix; unterstützt Wiederverwendung und explizite Löschung, löscht sich beim Destruktor automatisch.
