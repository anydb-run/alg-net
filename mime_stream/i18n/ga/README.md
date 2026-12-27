# mime_stream

Ríomhchlár aon-tréimhseach srutha do pharsáil RFC 5322 agus MIME, tógálaí teachtaireachtaí agus meaisín stádais trédhearcach do phointí SMTP.

Dearthaithe do shlabhra glactha, innéacsaithe agus seolta ríomhphoist: dhíchódú eochairfhocail chódaithe gan rialacha rialta, parsáil srutha ag aon theorain

## Gnéithe

- Meicnéal stáit shriantach aon-thurais sruthach, a ghlacann le bloic aonmhéide a chur isteach, a tháirgeann toradh comhsheasmhach le hanailís slánphacáiste
- Bailíonn sí réimseanna an phoistín, an t-uimhriú ciorclach agus achoimre téacs glain, agus gearraíonn sí an achoimre go sábháilte ag teorainneacha carachtair UTF-8
- Taifeadeann sí go beacht na naimhne tosaigh agus deireanaigh gach cheangaltán `multipart` il-leibhéalach sa sruth bailte bunaidh, gan comhchuid an cheangaltáin a chur in iascaire
- Blocálann sí go diana ceannairí rófhada, uasteorainn iomlán bailte na gceannairí agus leibhéal ró-dhomhain neadaithe
- Díchódú gan eipreach rialta ar fhocail chódaithe RFC 2047, a thacaíonn le Base64, Quoted-Printable agus lúbadh spáis idir focail in aice lena chéile
- Cruthaitheoir teachtaireachta RFC 5322 chaighdeánach, a blocálann ionstráil CRLF in ainm agus i luach an cheannta
- Meicnéal stáit dhúbailte agus athdhíchomhghárraithe poncanna SMTP RFC 5321 gan dáileachán, a thugann an líon bailte a d'úsáideadh ar ais go beacht

## Taispeántas úsáide

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Tógáil teachtaireachta RFC 5322 chaighdeánach
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Cur an maiséalaí i ngníomh mar shruth i mbloic bheaga
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Díchódú neamhspleách ar fhocail chódaithe RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Téip agus fill ar dhúbailt agus ar athdhíchomhghárrú poncanna SMTP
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

## Sonraí eangail

- `ParserCfg`: Socruithe teorainne don mhaiséalaí sruthach, lena n-áirítear `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` agus `max_snippet_byte`
- `MimeParser`: Meicnéal stáit mhaiséalaí sruthaigh, a chuireann `new`, `feed`, `finish` ar fáil
- `ParsedMail`: Torthaí an mhaiséala, lena n-áirítear `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` agus `attachment_li`
- `AttachmentMeta`: Meiteagairí ceangaltáin, lena n-áirítear `part_idx`, `file_name`, `content_type`, `disposition`, `offset` agus `len`
- `decode_rfc2047`: Díchódú gan eipreach rialta ar fhocail chódaithe RFC 2047, a thacaíonn le tionscnamh sábháilte go UTF-8, ASCII agus ISO-8859-1
- `MailBuilder`: Cruthaitheoir teachtaireachta RFC 5322, a thacaíonn le `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` agus `finish`
- `DotStuffer`: Meicnéal stáit dhúbailte poncanna SMTP, a chuireann `new`, `push`, `finish` ar fáil
- `DotUnstuffer`: Meicnéal stáit athdhíchomhghárraithe poncanna SMTP, a chuireann `new` agus `push` ar fáil, a thugann `DotStep` ar ais a thaispeánan an bhfuil sé críochnaithe agus an líon bailte a d'úsáideadh
- `Error`: Earráid-athróir, lena n-áirítear `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` agus `InvalidDotStream`
