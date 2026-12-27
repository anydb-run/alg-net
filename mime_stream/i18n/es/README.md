# mime_stream

Analizador, constructor de mensajes y máquina de estados transparente a los puntos SMTP para RFC 5322 y MIME, con un único recorrido y procesamiento por flujo.

Orientado a la recepción, indexación y entrega de correo electrónico, con decodificación de palabras codificadas sin expresiones regulares, análisis por flujo en cualquier límite de byte, localización de desplazamientos originales de archivos adjuntos, protección contra la inyección de encabezados y eliminación de duplicados mediante doblado de puntos.

## Características

- Máquina de estados finita de un único recorrido y procesamiento por flujo, compatible con la alimentación en bloques de cualquier tamaño de byte, con resultados coherentes con el análisis de paquetes completos
- Extrae campos del sobre, recuentos iterativos y resúmenes en texto plano, con los resúmenes truncados de forma segura en los límites de caracteres UTF-8
- Registra con precisión los intervalos de inicio y fin de los archivos adjuntos `multipart` de varios niveles dentro del flujo de bytes original, sin almacenar en caché el cuerpo de los adjuntos
- Bloquea estrictamente encabezados individuales excesivamente largos, el límite total de bytes de encabezado y anidamientos demasiado profundos
- Decodificación de palabras codificadas RFC 2047 sin expresiones regulares, con soporte para Base64, Quoted-Printable y la unión de palabras adyacentes separadas por espacios en blanco
- Constructor de mensajes RFC 5322 estandarizado, que bloquea la inyección de CRLF en nombres y valores de encabezado
- Máquina de estados para el doblado y la eliminación de duplicados de puntos en SMTP RFC 5321 sin asignaciones, que devuelve con precisión el número de bytes consumidos

## Ejemplos de uso

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Construir un mensaje RFC 5322 estandarizado
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Alimentar el analizador por flujo en pequeños bloques
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Decodificar por separado palabras codificadas RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Doblado y eliminación de duplicados de puntos en SMTP de ida y vuelta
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

## Descripción de las interfaces

- `ParserCfg`: Configuración de los límites del análisis por flujo, que incluye `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` y `max_snippet_byte`
- `MimeParser`: Máquina de estados para el análisis por flujo, que ofrece `new`, `feed` y `finish`
- `ParsedMail`: Resultado del análisis, que incluye `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` y `attachment_li`
- `AttachmentMeta`: Metadatos del archivo adjunto, que incluyen `part_idx`, `file_name`, `content_type`, `disposition`, `offset` y `len`
- `decode_rfc2047`: Decodifica palabras codificadas RFC 2047 sin expresiones regulares, con conversión segura a UTF-8, ASCII e ISO-8859-1
- `MailBuilder`: Constructor de mensajes RFC 5322, compatible con `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` y `finish`
- `DotStuffer`: Máquina de estados para el doblado de puntos en SMTP, que ofrece `new`, `push` y `finish`
- `DotUnstuffer`: Máquina de estados para la eliminación de duplicados de puntos en SMTP, que ofrece `new` y `push`, y devuelve un `DotStep` que indica si ha finalizado y el número de bytes consumidos
- `Error`: Enumeración de errores que abarca `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` e `InvalidDotStream`
