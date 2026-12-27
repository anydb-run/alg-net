# Codificación e decodificación do formato de liña dos paquetes DNS

Biblioteca de codificación e decodificación de paquetes DNS para entornos `no_std`, que depende de `alloc` e non de `serde` nin de expresións regulares. Cubre a cabeceira, as seccións de preguntas, os rexistros de recursos, a compresión de dominios, a fragmentación de textos excesivamente longos e as tramas con prefixo de lonxitude TCP, e limita estritamente durante a decodificación o número de saltos e a dirección dos punteiros de compresión.

## Características

- Compatibilidade completa con `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` e tipos descoñecidos `Raw`
- A codificación de dominios incorpora unha táboa de compresión con capacidade de pila fixa, sen necesidade dunha táboa de hash en heap, e desactiva a compresión dos dominios obxectivo de `SRV` conforme ao RFC 2782
- A decodificación de dominios obriga os punteiros de compresión a apuntar estritamente cara adiante, rexeitando saltos anteriores, autorreferencias, bucles, exceso de saltos, etiquetas demasiado longas e nomes completos excesivamente longos
- `TXT` excesivamente longos: codificación automática dividida en segmentos segundo o límite de caracteres, con reconstrución sen perdas durante a decodificación, compatible directamente con rexistros de claves públicas RSA-2048
- `encode_with_limit`: cando se supera o límite, revierte automaticamente os rexistros incompletos, activa a bandeira `TC` e actualiza o contador de cada segmento
- Ofrece `reverse_owner_key` para xerar claves invertidas en minúsculas e `normalize_name` para normalizar nomes, facilitando o almacenamento ordenado de pares clave-valor e a retrocesión ante prefixos con comodíns
- Ofrece `hinfo_rfc8482` para construír axudadamente rexistros e a codificación e decodificación de tramas con prefixo de lonxitude TCP

## Uso

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalización de dominios e xeración de claves invertidas
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Construción da cabeceira da resposta
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Codificación automática en segmentos de TXT excesivamente longos, incluíndo HINFO conforme ao RFC 8482 e EDNS0 OPT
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

  // Codificación, decodificación e encapsulamento en tramas TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Limitación da lonxitude do paquete e activación automática de TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Descrición das interfaces

### Paquetes e tramas

- `Message::encode`: codifica un paquete DNS completo e devolve un array de bytes
- `Message::encode_with_limit`: codifica segundo un límite de bytes; cando se supera, revierte o rexistro actual, activa `TC` e recorta os rexistros posteriores
- `Message::decode`: despois de comprobar a lonxitude, a seguridade dos punteiros, os límites entre rexistros e os bytes residuais, decodifica o contido nun `Message`
- `encode_tcp_frame`: engade un prefixo de lonxitude de dous bytes en formato big-endian e rexeita paquetes baleiros ou excesivamente longos
- `decode_tcp_frame_len`: lê un prefixo de lonxitude de dous bytes en formato big-endian e rexeita prefixos incompletos ou lonxitude cero
- `hinfo_rfc8482`: constrúe o corpo dun rexistro `HINFO` con `CPU` igual a `RFC8482` e `OS` baleiro

### Dominios e textos

- `normalize_name`: comprueba as lonxitudes das etiquetas e do nome completo, elimina un punto final único e converte o nome a minúsculas ASCII; para o dominio raíz, devolve unha cadea baleira
- `reverse_owner_key`: devolve as etiquetas en orde inversa como bytes ASCII en minúsculas, separados e rematados por `\0`; para o dominio raíz, devolve un array de bytes baleiro
- `encode_txt`: divide un slice de bytes de lonxitude arbitraria en varios segmentos de caracteres con prefixo de lonxitude e escríbeos nun búfer; se a entrada está baleira, escribe un único byte cero
- `decode_txt`: lê segmentos de caracteres consecutivos e reconstrúe sen perdas un array de bytes

### Constantes e tipos

- Constantes do protocolo: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` e as bandeiras da cabeceira `FLAG_*`
- Enumeracións: `QType`, `RCode`, `RData` e `Error`
- Estruturas: `Header`, `Question`, `ResourceRecord`, `EdnsOpt` e `Message`
