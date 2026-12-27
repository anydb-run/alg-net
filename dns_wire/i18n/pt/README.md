# Codificação e decodificação do formato de linha de pacotes DNS

Biblioteca de codificação e decodificação de pacotes DNS para ambientes `no_std`, com dependência de `alloc` e sem dependência de `serde` nem de expressões regulares. Abrange cabeçalhos de mensagem, seções de perguntas, registros de recursos, compressão de nomes de domínio, segmentação de textos extralongos e quadros com prefixo de comprimento TCP, e impõe limites rigorosos ao número e à direção dos saltos de ponteiros de compressão na fase de decodificação.

## Recursos

- Suporte completo a `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` e ao tipo desconhecido `Raw`
- A codificação de nomes de domínio inclui uma tabela de compressão com pilha de capacidade fixa, sem necessidade de tabela de hash alocada no heap, e desativa a compressão de nomes de destino em registros `SRV` conforme o RFC 2782
- A decodificação de nomes de domínio exige que os ponteiros de compressão apontem estritamente para trás, rejeitando saltos para frente, autorreferências, ciclos, número excessivo de saltos, rótulos extralongos e nomes completos extralongos
- Registros `TXT` extralongos são automaticamente divididos em segmentos conforme o limite de caracteres durante a codificação e remontados sem perdas na decodificação, suportando diretamente registros de chaves públicas RSA-2048
- `encode_with_limit` reverte automaticamente registros incompletos ao atingir o limite, define a flag `TC` e atualiza a contagem de cada segmento
- Fornece `reverse_owner_key` para gerar chaves em minúsculas e ordem inversa, além de `normalize_name` para normalizar nomes, facilitando o armazenamento ordenado de chaves e valores e a retrocessão de prefixos com curingas
- Fornece `hinfo_rfc8482` para construção auxiliar e codificação/decodificação de quadros com prefixo de comprimento TCP

## Uso

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalização de nomes e geração de chaves em ordem inversa
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Construção do cabeçalho de resposta
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Codificação automática em segmentos de TXT extralongos, incluindo HINFO conforme RFC 8482 e EDNS0 OPT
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

  // Codificação, decodificação e encapsulamento em quadros TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Limite do tamanho do pacote e definição automática da flag TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Descrição das interfaces

### Pacotes e quadros

- `Message::encode`: codifica um pacote DNS completo e retorna um array de bytes
- `Message::encode_with_limit`: codifica de acordo com um limite de bytes; ao ultrapassá-lo, reverte o registro atual, define a flag `TC` e interrompe os registros subsequentes
- `Message::decode`: decodifica para `Message` após validar o comprimento, a segurança dos ponteiros, os limites entre segmentos de registros e quaisquer bytes residuais
- `encode_tcp_frame`: adiciona um prefixo de comprimento de dois bytes em ordem big-endian e rejeita pacotes vazios ou extralongos
- `decode_tcp_frame_len`: lê um prefixo de comprimento de dois bytes em ordem big-endian e rejeita prefixos truncados ou comprimento zero
- `hinfo_rfc8482`: constrói o payload de um registro `HINFO` com `CPU` definido como `RFC8482` e `OS` vazio

### Nomes e textos

- `normalize_name`: valida os rótulos e o nome completo, remove um ponto final único e converte para minúsculas ASCII; nomes de domínio raiz retornam uma string vazia
- `reverse_owner_key`: retorna os bytes em minúsculas ASCII dos rótulos em ordem inversa, separados e terminados por `\0`; nomes de domínio raiz retornam um array de bytes vazio
- `encode_txt`: divide um slice de bytes de qualquer comprimento em múltiplos segmentos de caracteres com prefixo de comprimento e os grava em um buffer; entradas vazias geram um único byte zero
- `decode_txt`: lê segmentos de caracteres consecutivos e os une sem perdas em um array de bytes

### Constantes e tipos

- Constantes do protocolo: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` e as flags de cabeçalho `FLAG_*`
- Tipos enumerados: `QType`, `RCode`, `RData`, `Error`
- Estruturas: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
