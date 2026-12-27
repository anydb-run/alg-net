# mime_stream

Pasatze bakarreko fluxu-oinarrituko RFC 5322 eta MIME analitzailea, mezu-egilea eta SMTP puntu-transparentzia-egoera-makina。

Mezuak jasotzeko, indexatzeko eta entregatzeko kateetarako; erregularririk erabili gabe kodeatutako hitzen deskodeatzea, edozein byte-mugan fluxu-analisia, eranskinen jatorrizko desplazamenduen kokapena, buru-injekzioaren aurkako babesa eta puntu-bikoiztearen birkokatzeak kentzea lortzen ditu。

## Ezaugarriak

- Pasatze bakarreko fluxu-oinarrituko egoera-muga-makina; edozein byte-zatitan ematea onartzen du, eta irteera pakete osoaren analisia berdin da
- Envelopako atalak, ziklo-kontagailua eta testu hutseko laburpena ateratzen ditu; laburpena UTF-8 karaktere-mugetan modu seguruan moztuta dago
- Maila anitzeko `multipart` eranskinen jatorrizko byte-fluxuko hasiera- eta amaiera-tarteak zehaztasunez erregistratzen ditu, eranskinen gorputza altxortu gabe
- Buru bakarreko balio gehiegizko luzeak, buru guztizko byte-muga gainditzea eta sarketa sakon gehiegizkoa zorrotz blokeatzen ditu
- Erregularririk erabili gabe RFC 2047 kodeatutako hitzen deskodeatzea; Base64, Quoted-Printable eta ondoko hitzen arteko hutsuneen bateratzea onartzen du
- RFC 5322 mezu-egile estandarra; buru-izen eta -balioetako CRLF injekzioak blokeatzen ditu
- Esleipenik gabeko SMTP RFC 5321 puntu-bikoizte eta birkokatzeak kentzeko egoera-makina; kontsumitutako byte kopurua zehaztasunez itzultzen du

## Erabilera-adibidea

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Eraiki RFC 5322 mezu estandarra
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Ematu bloke txikietan analitzaileari fluxu bidez
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Deskodeatu bereizita RFC 2047 kodeatutako hitzak
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP puntu-bikoizte eta birkokatzeen bidai osoa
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

## Interfazeen deskribapena

- `ParserCfg`：fluxu-analisiaren muga-konfigurazioa；`max_header_line_byte`、`max_header_total_byte`、`max_nest_depth` eta `max_snippet_byte` barne hartzen ditu
- `MimeParser`：fluxu-analisiaren egoera-makina；`new`、`feed` eta `finish` eskaintzen ditu
- `ParsedMail`：analisiaren emaitza；`from`、`to_li`、`cc_li`、`subject`、`date`、`message_id`、`in_reply_to`、`auto_submitted`、`received_cnt`、`snippet` eta `attachment_li` barne hartzen ditu
- `AttachmentMeta`：eranskinearen metadatuak；`part_idx`、`file_name`、`content_type`、`disposition`、`offset` eta `len` barne hartzen ditu
- `decode_rfc2047`：erregularririk erabili gabe RFC 2047 kodeatutako hitzak deskodeatzen ditu；UTF-8、ASCII eta ISO-8859-1 arteko bihurketa seguruak onartzen ditu
- `MailBuilder`：RFC 5322 mezu-egilea；`from`、`to`、`cc`、`subject`、`date`、`message_id`、`reply_to`、`references`、`received`、`header`、`body_text` eta `finish` onartzen ditu
- `DotStuffer`：SMTP puntu-bikoizteko egoera-makina；`new`、`push` eta `finish` eskaintzen ditu
- `DotUnstuffer`：SMTP puntu-birkokatzeak kentzeko egoera-makina；`new` eta `push` eskaintzen ditu，eta `DotStep` itzultzen du，amaiera eta kontsumitutako byte kopurua adierazteko
- `Error`：errore-enumeratora；`HeaderTooLarge`、`HeaderLineTooLong`、`MaxNestDepth`、`CrlfInjection`、`MalformedHeader`、`MalformedMime` eta `InvalidDotStream` barne hartzen ditu
