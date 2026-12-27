# mime_stream

Parser, construtor de mensagens e máquina de estados de transparência de pontos SMTP de fluxo único para RFC 5322 e MIME.

Projetado para o pipeline de recebimento, indexação e entrega de e-mails, com decodificação de palavras codificadas sem regex, análise de fluxo em qualquer limite de byte, localização do deslocamento original dos anexos, proteção contra injeção de cabeçalhos e remoção de duplicatas por duplicação de pontos.

## Recursos

- Máquina de estados finitos de fluxo único, compatível com entrada em blocos de qualquer tamanho de byte, com resultados consistentes com a análise de pacotes completos
- Extrai campos do envelope, realiza contagem iterativa e gera resumos em texto puro, truncados de forma segura nos limites de caracteres UTF-8
- Registra com precisão os intervalos de início e fim de anexos `multipart` de múltiplos níveis no fluxo de bytes original, sem armazenar em cache o corpo dos anexos
- Bloqueia estritamente cabeçalhos individuais excessivamente longos, limites excedidos no tamanho total dos cabeçalhos e aninhamentos excessivamente profundos
- Decodificação de palavras codificadas RFC 2047 sem regex, com suporte a Base64, Quoted-Printable e junção de palavras adjacentes separadas por espaços
- Construtor de mensagens RFC 5322 normalizado que bloqueia a injeção de CRLF em nomes e valores de cabeçalhos
- Máquina de estados para duplicação e remoção de pontos SMTP RFC 5321 sem alocação de memória, retornando com precisão o número de bytes consumidos

## Exemplo de uso

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Construir uma mensagem RFC 5322 normalizada
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Alimentar o parser em pequenos blocos de fluxo
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Decodificar palavras codificadas RFC 2047 de forma independente
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Realizar ida e volta com duplicação e remoção de pontos SMTP
  let mut stuffed = Vec::new();
  let mut stuffer = DotStuffer::new();
  stuffer.push(&raw, &mut stuffed);
  stuffer.finish(&mut stuffed);

  let mut restored = Vec::new();
  let mut unstuffer = DotUnstuffer::new();
  let step = unstuffer.push(&stuffed, &mut restored)?;
  assert_eq!(
    step,
    DotStep::Done {
      consumed: stuffed.len()
    }
  );
  assert_eq!(restored, raw);
  println!("dot_roundtrip_len={}", restored.len());
  Ok(())
}
```

## Descrição das interfaces

- `ParserCfg`: Configuração dos limites de análise de fluxo, incluindo `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` e `max_snippet_byte`
- `MimeParser`: Máquina de estados para análise de fluxo, fornecendo `new`, `feed` e `finish`
- `ParsedMail`: Resultado da análise, incluindo `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` e `attachment_li`
- `AttachmentMeta`: Metadados do anexo, incluindo `part_idx`, `file_name`, `content_type`, `disposition`, `offset` e `len`
- `decode_rfc2047`: Decodifica palavras codificadas RFC 2047 sem regex, com conversões seguras para UTF-8, ASCII e ISO-8859-1
- `MailBuilder`: Construtor de mensagens RFC 5322, compatível com `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` e `finish`
- `DotStuffer`: Máquina de estados para duplicação de pontos SMTP, fornecendo `new`, `push` e `finish`
- `DotUnstuffer`: Máquina de estados para remoção de duplicatas de pontos SMTP, fornecendo `new` e `push`, retornando `DotStep` indicando o fim e o número de bytes consumidos
- `Error`: Enumeração de erros, abrangendo `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` e `InvalidDotStream`
