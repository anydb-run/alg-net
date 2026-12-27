# Codifica/decodifica del formato wire dei pacchetti DNS

Libreria di codifica/decodifica dei pacchetti DNS per ambienti `no_std`, con dipendenza da `alloc`, senza dipendenze da `serde` o espressioni regolari. Copre l'intestazione del messaggio, la sezione delle domande, i record delle risorse, la compressione dei nomi a dominio, la suddivisione in segmenti di testo di lunghezza superiore al limite e i frame con prefisso di lunghezza TCP, e limita rigorosamente il numero e la direzione dei puntatori di compressione durante la fase di decodifica.

## Caratteristiche

- Supporto completo per `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` e tipo sconosciuto `Raw`
- La codifica dei nomi a dominio include una tabella di compressione a capacità fissa su stack, senza tabelle hash in heap, e disabilita la compressione per i domini target di `SRV` in conformità alla RFC 2782
- La decodifica dei nomi a dominio impone ai puntatori di compressione di fare riferimento rigorosamente in avanti, rifiutando salti all'indietro, auto-riferimenti, cicli, salti oltre il limite, etichette troppo lunghe e nomi completi troppo lunghi
- I record `TXT` di lunghezza superiore al limite vengono automaticamente suddivisi e codificati secondo il limite massimo per segmento di caratteri; durante la decodifica si esegue una ricomposizione senza perdite, supportando direttamente record di tipo chiave pubblica RSA-2048
- `encode_with_limit` esegue automaticamente il rollback dei record non completi in caso di superamento del limite, imposta il flag `TC` e aggiorna i contatori di ciascuna sezione
- Fornisce la funzione `reverse_owner_key` per generare chiavi in ordine inverso minuscolo e `normalize_name` per la normalizzazione, utili per lo storage chiave-valore ordinato e il fallback del prefaccio jolly
- Fornisce l'ausilio `hinfo_rfc8482` per la costruzione e la codifica/decodifica dei frame con prefisso di lunghezza TCP

## Utilizzo

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Generazione di chiavi in ordine inverso e normalizzazione del nome a dominio
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Costruzione dell'intestazione del messaggio di risposta
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Codifica automatica in segmenti di TXT di lunghezza superiore al limite, con HINFO RFC 8482 e EDNS0 OPT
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

  // Codifica/decodifica e incapsulamento in frame TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Limitazione della lunghezza del pacchetto con impostazione automatica di TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Descrizione dell'interfaccia

### Messaggi e frame

- `Message::encode`: codifica l'intero pacchetto DNS e restituisce un array di byte
- `Message::encode_with_limit`: codifica con un limite di byte; in caso di superamento esegue il rollback del record corrente, imposta `TC` e tronca i record successivi
- `Message::decode`: decodifica in `Message` dopo aver verificato la lunghezza, la sicurezza dei puntatori, i confini dei record in ciascuna sezione e i byte di coda
- `encode_tcp_frame`: aggiunge un prefisso di lunghezza big-endian di due byte, rifiutando pacchetti vuoti o eccessivamente lunghi
- `decode_tcp_frame_len`: legge il prefisso di lunghezza big-endian di due byte, rifiutando prefissi troncanti o di lunghezza zero
- `hinfo_rfc8482`: costruisce il payload del record `HINFO` con `CPU` impostato a `RFC8482` e `OS` vuoto

### Nomi a dominio e testo

- `normalize_name`: valida la lunghezza delle etichette e del nome completo, rimuove un punto finale singolo e converte in minuscolo ASCII; per il nome a dominio di radice restituisce la stringa vuota
- `reverse_owner_key`: restituisce i byte minuscoli ASCII nell'ordine inverso delle etichette, separati e conclusi da `\0`; per il nome a dominio di radice restituisce un array di byte vuoto
- `encode_txt`: suddivide un array di byte di qualsiasi lunghezza in più segmenti di caratteri con prefisso di lunghezza e li scrive nel buffer; per input vuoto scrive un singolo byte zero
- `decode_txt`: legge i segmenti di caratteri consecutivi e li ricomponde in modo senza perdite in un array di byte

### Costanti e tipi

- Costanti di protocollo: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` e flag dell'intestazione del messaggio `FLAG_*`
- Tipi enum: `QType`, `RCode`, `RData`, `Error`
- Strutture: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
