# mime_stream

Analizador, construtor de mensaxes e máquina de estados transparente para a duplicación de puntos SMTP baseados nunha única pasada de fluxo RFC 5322 e MIME.

Dirixido á cadea de recepción, indexación e entrega de correo, implementa sen expresións regulares a descodificación de palabras codificadas, análise de fluxo en calquera límite de bytes, localización do desprazamento orixinal dos anexos, protección contra a inxección de cabeceiras e eliminación de duplicados por duplicación de puntos.

## Características

- Máquina de estados finita de fluxo nunha única pasada, que permite introducir datos en bloques de bytes arbitrarios e produce unha saída consistente coa análise do paquete completo.
- Extrae os campos do sobre, a contaxe de bucles e un resumo en texto plano, truncado de forma segura nos límites de caracteres UTF-8.
- Rexistra con precisión os intervalos de inicio e fin dos anexos `multipart` de varios niveis no fluxo de bytes orixinal, sen almacenar en caché o contido dos anexos.
- Intercepta estritamente cabeceiras individuais excesivamente longas, o excedente do límite total de bytes de cabeceiras e anidacións demasiado profundas.
- Descodificación sen expresións regulares de palabras codificadas RFC 2047, con soporte para Base64, Quoted-Printable e o rebatimento de espazos entre palabras adxacentes.
- Construtor de mensaxes RFC 5322 normalizado que intercepta a inxección de CRLF nos nomes e valores das cabeceiras.
- Máquina de estados sen asignacións para a duplicación e eliminación de duplicados de puntos SMTP RFC 5321, que devolve con precisión o número de bytes consumidos.

## Exemplo de uso

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Construír unha mensaxe RFC 5322 conforme
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Introducir no analizador en pequenos bloques de fluxo
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Descodificar por separado palabras codificadas RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Duplicación e eliminación de duplicados de puntos SMTP nunha operación de ida e volta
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

## Descrición das interfaces

- `ParserCfg`: configuración dos límites da análise de fluxo, que inclúe `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` e `max_snippet_byte`
- `MimeParser`: máquina de estados para a análise de fluxo, que ofrece `new`, `feed` e `finish`
- `ParsedMail`: resultado da análise, que inclúe `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` e `attachment_li`
- `AttachmentMeta`: metadatos dun anexo, que inclúen `part_idx`, `file_name`, `content_type`, `disposition`, `offset` e `len`
- `decode_rfc2047`: descodificación sen expresións regulares de palabras codificadas RFC 2047, con conversións seguras a UTF-8, ASCII e ISO-8859-1
- `MailBuilder`: construtor de mensaxes RFC 5322, compatible con `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` e `finish`
- `DotStuffer`: máquina de estados para a duplicación de puntos SMTP, que ofrece `new`, `push` e `finish`
- `DotUnstuffer`: máquina de estados para a eliminación de duplicados de puntos SMTP, que ofrece `new` e `push` e devolve un `DotStep` que indica se se alcanzou o final e o número de bytes consumidos
- `Error`: enumeración de erros que abrangue `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` e `InvalidDotStream`
