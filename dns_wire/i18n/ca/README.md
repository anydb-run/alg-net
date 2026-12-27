# Codificació i descodificació del format de línia dels paquets DNS

Biblioteca de codificació i descodificació de paquets DNS per a entorns `no_std`, que depèn de `alloc` però no de `serde` ni d'expressions regulars. Abasta el capçal, els segments de pregunta, els registres de recursos, la compressió de noms de domini, la segmentació de textos excessivament llargs i les trames amb prefix de longitud TCP; a més, durant la descodificació limita estrictament el nombre i la direcció dels salts dels punters de compressió.

## Funcionalitats

- Compatibilitat completa amb `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` i el tipus desconegut `Raw`
- La codificació de noms de domini incorpora una taula de compressió amb capacitat d'apilament fixa, sense necessitat d'una taula de hash en heap; a més, desactiva la compressió dels noms de domini objectiu dels registres `SRV` d'acord amb RFC 2782
- La descodificació de noms de domini imposa que els punters de compressió apuntin estrictament cap enrere, i rebutja els salts endavant, les referències a si mateixos, els bucles, els límits de salts superats, les etiquetes excessivament llargues i els noms complets excessivament llargs
- Els registres `TXT` excessivament llargs es codifiquen automàticament segmentant-los segons el límit màxim de caràcters per segment, i es tornen a concatenar sense pèrdues durant la descodificació, cosa que permet processar directament registres de claus públiques RSA-2048
- `encode_with_limit` revoca automàticament els registres incomplets quan se supera el límit, estableix el bit `TC` i actualitza el recompte de cada segment
- Ofereix `reverse_owner_key` per generar claus en minúscules amb les etiquetes en ordre invers, i `normalize_name` per normalitzar els noms, facilitant l'emmagatzematge ordenat de clau-valor i la retrocessió a prefixos amb comodins
- Ofereix `hinfo_rfc8482` per construir registres de manera auxiliar i per codificar/descodificar trames amb prefix de longitud TCP

## Ús

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalització de noms i generació de claus en ordre invers
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Construcció del capçal de resposta
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Codificació automàtica en segments de TXT excessivament llargs, incloent HINFO segons RFC 8482 i EDNS0 OPT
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

  // Codificació, descodificació i encapsulament en trames TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Limitació de la longitud del paquet i activació automàtica del bit TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Descripció de les interfícies

### Paquets i trames

- `Message::encode`: codifica un paquet DNS complet i retorna un array de bytes
- `Message::encode_with_limit`: codifica segons un límit de bytes; quan se supera, revoca el registre actual, estableix el bit `TC` i talla els registres posteriors
- `Message::decode`: valida la longitud, la seguretat dels punters, els límits entre registres i els bytes residuals, i descodifica el paquet com a `Message`
- `encode_tcp_frame`: afegeix un prefix de longitud de dos bytes en format big-endian i rebutja paquets buits o excessivament llargs
- `decode_tcp_frame_len`: llegeix un prefix de longitud de dos bytes en format big-endian i rebutja prefixos incomplets o longituds nul·les
- `hinfo_rfc8482`: construeix la càrrega útil d'un registre `HINFO` amb `CPU` igual a `RFC8482` i `OS` buit

### Noms de domini i textos

- `normalize_name`: valida les etiquetes i la longitud del nom complet, elimina un punt final únic i converteix el nom a minúscules ASCII; per al domini arrel retorna una cadena buida
- `reverse_owner_key`: retorna els bytes ASCII en minúscules de les etiquetes en ordre invers, separats i acabats amb `\0`; per al domini arrel retorna un array de bytes buit
- `encode_txt`: divideix un fragment de bytes de qualsevol longitud en diversos segments de caràcters amb prefix de longitud i els escriu en un búfer; si l'entrada és buida, escriu un únic byte zero
- `decode_txt`: llegeix segments de caràcters consecutius i els concatena sense pèrdues en un array de bytes

### Constants i tipus

- Constants del protocol: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` i els indicadors del capçal `FLAG_*`
- Tipus enumerats: `QType`, `RCode`, `RData`, `Error`
- Estructures: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
