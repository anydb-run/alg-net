# mime_stream

Analyseur de RFC 5322 et MIME en un seul passage en flux, constructeur de messages et machine à états de transparence des points SMTP.

Conçu pour la chaîne de réception, d'indexation et de livraison des courriels, il réalise sans expression régulière le décodage des mots codés, l'analyse en flux à toute limite d'octet, la localisation des décalages bruts des pièces jointes, la protection contre l'injection d'en-têtes et la déduplication des points doublés.

## Fonctionnalités

- Machine à états finis en flux, en un seul passage, acceptant l'alimentation par blocs d'octets de toute taille et produisant un résultat identique à celui d'une analyse de paquet complet
- Extrait les champs de l'enveloppe, le comptage des boucles et un résumé en texte brut, ce dernier étant tronqué en toute sécurité aux limites de caractères UTF-8
- Enregistre précisément les bornes de début et de fin de chaque pièce jointe `multipart` à plusieurs niveaux dans le flux d'octets brut, sans mettre en cache le corps des pièces jointes
- Blocke strictement les en-têtes individuels trop longs, le dépassement de la limite totale d'octets d'en-têtes et le dépassement de la profondeur d'imbrication maximale
- Décodage des mots codés RFC 2047 sans expression régulière, avec prise en charge de Base64, Quoted-Printable et du regroupement des espaces entre mots adjacents
- Constructeur de messages conforme à la RFC 5322, bloquant l'injection de CRLF dans les noms et les valeurs d'en-têtes
- Machine à états sans allocation pour la duplication et la déduplication des points selon la RFC 5321 SMTP, renvoyant précisément le nombre d'octets consommés

## Exemples d'utilisation

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Construire un message conforme à la RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Alimenter l'analyseur en flux par petits blocs
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Décoder indépendamment les mots codés RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Aller-retour de duplication et de déduplication des points SMTP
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

## Description des interfaces

- `ParserCfg` : configuration des limites d'analyse en flux, incluant `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` et `max_snippet_byte`
- `MimeParser` : machine à états pour l'analyse en flux, exposant `new`, `feed` et `finish`
- `ParsedMail` : résultat de l'analyse, incluant `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` et `attachment_li`
- `AttachmentMeta` : métadonnées de la pièce jointe, incluant `part_idx`, `file_name`, `content_type`, `disposition`, `offset` et `len`
- `decode_rfc2047` : décode les mots encodés RFC 2047 sans expression régulière, avec conversions sûres en UTF-8, ASCII et ISO-8859-1
- `MailBuilder` : constructeur de messages RFC 5322, prenant en charge `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` et `finish`
- `DotStuffer` : machine à états de doublement des points en SMTP, offrant `new`, `push` et `finish`
- `DotUnstuffer` : machine à états de dédoublonnage des points en SMTP, offrant `new` et `push`, renvoyant un `DotStep` indiquant la fin et le nombre d'octets consommés
- `Error` : énumération d'erreurs couvrant `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` et `InvalidDotStream`
