# Codificare/decodificare a formatului liniar al pachetelor DNS

Bibliotecă de codificare/decodificare a pachetelor DNS pentru medii `no_std`, care depinde de `alloc`, dar nu de `serde` sau expresii regulate. Acoperă antetul mesajului, secțiunea de întrebări, înregistrările de resurse, compresia numelor de domeniu, segmentarea textului de lungime excesivă și cadrele cu prefix de lungime TCP, impunând în timpul decodificării o limită strictă asupra numărului și direcției pointerilor de compresie.

## Caracteristici

- Suport complet pentru `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` și tipul necunoscut `Raw`
- Codificarea numelor de domeniu include o tabelă de compresie cu stivă de dimensiune fixă, fără a necesita o tabelă hash pe heap; în plus, pentru numele de domeniu țintă din `SRV`, compresia este dezactivată conform RFC 2782
- Decodificarea numelor de domeniu impune ca pointerii de compresie să indice strict înainte, respingând salturile înapoi, referințele la sine, buclele, depășirea numărului maxim de salturi, etichetele prea lungi și numele complete prea lungi
- `TXT`-urile de lungime excesivă sunt codificate automat prin divizarea în segmente conform limitei de caractere, iar la decodificare sunt reconstituite fără pierderi, permițând suportul direct pentru înregistrări de tip cheie publică RSA-2048
- `encode_with_limit` anulează automat înregistrările incomplete atunci când se depășește limita, setează flag-ul `TC` și actualizează contoarele pentru fiecare segment
- Furnizează `reverse_owner_key` pentru chei inversate și scrise cu litere mici, precum și `normalize_name` pentru normalizare, facilitând stocarea ordonată a perechilor cheie-valoare și revenirea la prefixele cu wildcard
- Furnizează `hinfo_rfc8482` pentru construirea auxiliară și codificare/decodificare a cadrelor cu prefix de lungime TCP

## Utilizare

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalizarea numelor de domeniu și generarea cheilor inversate
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Construirea antetului mesajului de răspuns
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Codificarea automată în segmente a TXT-urilor de lungime excesivă, împreună cu HINFO conform RFC 8482 și EDNS0 OPT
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

  // Codificare/decodificare și încapsulare în cadre TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Limitarea lungimii pachetului și setarea automată a flag-ului TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Descrierea interfețelor

### Pachete și cadre

- `Message::encode`: Codifică un pachet DNS complet și returnează un tablou de octeți
- `Message::encode_with_limit`: Codifică conform unei limite în octeți; la depășire, anulează înregistrarea curentă, setează `TC` și taie înregistrările ulterioare
- `Message::decode`: Verifică lungimea, siguranța pointerilor, limitele fiecărui segment de înregistrare și octeții reziduali, apoi decodifică într-un `Message`
- `encode_tcp_frame`: Adaugă un prefix de lungime de doi octeți în format big-endian și respinge pachetele goale sau prea lungi
- `decode_tcp_frame_len`: Citește un prefix de lungime de doi octeți în format big-endian și respinge prefixele trunchiate sau lungimea zero
- `hinfo_rfc8482`: Construiește un payload de înregistrare `HINFO` cu `CPU` setat la `RFC8482` și `OS` gol

### Nume de domeniu și text

- `normalize_name`: Verifică etichetele și lungimea numelui complet, elimină un punct final unic și convertește în litere mici ASCII; numele de domeniu rădăcină returnează un șir gol
- `reverse_owner_key`: Returnează octeții ASCII ai etichetelor în ordine inversă, separați și terminați cu `\0`; numele de domeniu rădăcină returnează un tablou de octeți gol
- `encode_txt`: Împarte orice felie de octeți de lungime arbitrară în segmente de caractere cu prefix de lungime și le scrie în buffer; o intrare goală generează un singur octet zero
- `decode_txt`: Citește segmente consecutive de caractere și le reconstituie fără pierderi într-un tablou de octeți

### Constante și tipuri

- Constante de protocol: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` și flag-urile din antetul mesajului `FLAG_*`
- Tipuri enumerare: `QType`, `RCode`, `RData`, `Error`
- Structuri: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
