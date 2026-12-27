# Kodowanie i dekodowanie formatu komunikatów DNS

Biblioteka do kodowania i dekodowania komunikatów DNS w środowisku `no_std`, zależna od `alloc`, bez zależności od `serde` i wyrażeń regularnych. Obsługuje nagłówek komunikatu, sekcję pytań, rekordy zasobów, kompresję nazw domenowych, fragmentację bardzo długich tekstów oraz ramki z prefiksem długości TCP, a na etapie dekodowania ściśle ogranicza liczbę i kierunek skoków wskaźników kompresji.

## Funkcjonalności

- Pełne wsparcie dla typów `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` oraz nieznanego typu `Raw`
- Kodowanie nazw domenowych wykorzystuje wbudowaną tabelę kompresji o stałej pojemności stosu, bez potrzeby użycia tabeli haszowej na stercie; zgodnie z RFC 2782 kompresja jest wyłączona dla nazw domen docelowych w rekordach `SRV`
- Dekodowanie nazw domenowych wymusza, aby wskaźniki kompresji wskazywały ściśle do przodu; odrzuca skoki wstecz, odwołania do samego siebie, cykle, przekroczenie limitu skoków, zbyt długie etykiety i zbyt długie pełne nazwy
- Bardzo długie rekordy `TXT` są automatycznie dzielone na segmenty zgodnie z limitem długości znaku i kodowane; podczas dekodowania są łączone bez strat, co bezpośrednio umożliwia obsługę rekordów zawierających klucze publiczne RSA-2048
- `encode_with_limit` w przypadku przekroczenia limitu automatycznie cofa niekompletny rekord, ustawia flagę `TC` i aktualizuje liczniki poszczególnych segmentów
- Dostarcza funkcję `reverse_owner_key` do generowania kluczy w odwrotnej kolejności i w małych literach oraz `normalize_name` do normalizacji nazw, co ułatwia uporządkowane przechowywanie par klucz–wartość i obsługę prefiksów z symbolami wieloznacznymi
- Dostarcza `hinfo_rfc8482` do pomocniczego tworzenia rekordów oraz kodowanie i dekodowanie ramek z prefiksem długości TCP

## Użycie

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalizacja nazwy i generowanie klucza w odwrotnej kolejności
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Tworzenie nagłówka komunikatu odpowiedzi
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Automatyczne kodowanie bardzo długiego TXT na segmenty, z HINFO zgodnym z RFC 8482 i EDNS0 OPT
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

  // Kodowanie, dekodowanie i opakowywanie w ramki TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Ograniczenie długości komunikatu i automatyczne ustawienie flagi TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Opis interfejsu

### Komunikaty i ramki

- `Message::encode`: koduje kompletny komunikat DNS i zwraca tablicę bajtów
- `Message::encode_with_limit`: koduje komunikat zgodnie z limitem bajtów; w przypadku przekroczenia limitu cofa bieżący rekord, ustawia flagę `TC` i odcina kolejne rekordy
- `Message::decode`: po sprawdzeniu długości, bezpieczeństwa wskaźników, granic poszczególnych rekordów oraz bajtów końcowych dekoduje dane do postaci `Message`
- `encode_tcp_frame`: dodaje dwubajtowy prefiks długości w formacie big-endian; odrzuca puste i zbyt długie komunikaty
- `decode_tcp_frame_len`: odczytuje dwubajtowy prefiks długości w formacie big-endian; odrzuca ucięte prefiksy i zerową długość
- `hinfo_rfc8482`: tworzy ładunek rekordu `HINFO` z `CPU` równym `RFC8482` i pustym polem `OS`

### Nazwy domenowe i teksty

- `normalize_name`: sprawdza długość etykiet i pełnej nazwy, usuwa pojedynczą kropkę końcową i konwertuje na małe litery ASCII; dla domeny rootowej zwraca pusty ciąg znaków
- `reverse_owner_key`: zwraca bajty małych liter ASCII w odwrotnej kolejności etykiet, oddzielone znakiem `\0` i zakończone nim; dla domeny rootowej zwraca pustą tablicę bajtów
- `encode_txt`: dzieli wycinek bajtów dowolnej długości na segmenty znaków z prefiksem długości i zapisuje je do bufora; dla pustego wejścia zapisuje pojedynczy bajt zero
- `decode_txt`: odczytuje kolejne segmenty znaków i łączy je bez strat w tablicę bajtów

### Stałe i typy

- Stałe protokołu: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` oraz flagi nagłówka komunikatu `FLAG_*`
- Typy wyliczeniowe: `QType`, `RCode`, `RData`, `Error`
- Struktury: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
