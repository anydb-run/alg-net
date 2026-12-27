# Codificación y decodificación del formato de línea de los mensajes DNS

Biblioteca de codificación y decodificación de mensajes DNS para entornos `no_std`, que depende de `alloc` y no de `serde` ni de expresiones regulares. Cubre el encabezado, la sección de preguntas, los registros de recursos, la compresión de nombres de dominio, la segmentación de texto extralargo y los marcos con prefijo de longitud TCP, además de limitar estrictamente durante la decodificación el número y la dirección de los saltos de los punteros de compresión.

## Características

- Compatibilidad completa con `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` y el tipo desconocido `Raw`
- La codificación de nombres de dominio incluye una tabla de compresión integrada con capacidad de pila fija, sin necesidad de tablas hash en el montón, y desactiva la compresión de los nombres de dominio objetivo de `SRV` conforme a RFC 2782
- La decodificación de nombres de dominio exige que los punteros de compresión apunten estrictamente hacia atrás, rechazando saltos hacia adelante, autorreferencias, bucles, exceso de saltos, etiquetas extralargas y nombres completos extralargos
- Los `TXT` extralargos se dividen automáticamente en segmentos según el límite de caracteres al codificar y se vuelven a unir sin pérdida al decodificar, lo que permite soportar directamente registros de claves públicas RSA-2048
- `encode_with_limit` revierte automáticamente los registros incompletos cuando se supera el límite, establece el indicador `TC` y actualiza el recuento de cada segmento
- Proporciona `reverse_owner_key` para generar claves invertidas en minúsculas y `normalize_name` para normalizar nombres, facilitando el almacenamiento ordenado de claves y valores y la retroalimentación de prefijos con comodines
- Proporciona `hinfo_rfc8482` para la construcción auxiliar y la codificación y decodificación de marcos con prefijo de longitud TCP

## Uso

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalización de nombres y generación de claves invertidas
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Construcción del encabezado del mensaje de respuesta
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Codificación automática en segmentos de TXT extralargos, con HINFO conforme a RFC 8482 y EDNS0 OPT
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

  // Codificación, decodificación y encapsulamiento en marcos TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Limitación de la longitud del mensaje y establecimiento automático de TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Descripción de las interfaces

### Mensajes y marcos

- `Message::encode`: codifica un mensaje DNS completo y devuelve un array de bytes
- `Message::encode_with_limit`: codifica según un límite de bytes; si se supera, revierte el registro actual, establece `TC` y trunca los registros siguientes
- `Message::decode`: decodifica en un `Message` tras verificar la longitud, la seguridad de los punteros, los límites de cada registro y los bytes sobrantes
- `encode_tcp_frame`: añade un prefijo de longitud de dos bytes en formato big-endian y rechaza mensajes vacíos o extralargos
- `decode_tcp_frame_len`: lee un prefijo de longitud de dos bytes en formato big-endian y rechaza prefijos truncados o de longitud cero
- `hinfo_rfc8482`: construye la carga útil de un registro `HINFO` con `CPU` igual a `RFC8482` y `OS` vacío

### Nombres de dominio y texto

- `normalize_name`: valida las etiquetas y la longitud del nombre completo, elimina un punto final único y convierte a minúsculas ASCII; los nombres de dominio raíz devuelven una cadena vacía
- `reverse_owner_key`: devuelve los bytes ASCII en minúsculas de las etiquetas en orden inverso, separados y terminados por `\0`; los nombres de dominio raíz devuelven un array de bytes vacío
- `encode_txt`: divide un slice de bytes de cualquier longitud en varios segmentos de caracteres con prefijo de longitud y los escribe en un búfer; una entrada vacía genera un único byte cero
- `decode_txt`: lee segmentos de caracteres consecutivos y los une sin pérdida para obtener un array de bytes

### Constantes y tipos

- Constantes del protocolo: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` y los indicadores del encabezado `FLAG_*`
- Tipos enumerados: `QType`, `RCode`, `RData`, `Error`
- Estructuras: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
