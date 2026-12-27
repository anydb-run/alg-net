# mime_stream

Analizues me rrjedhë të vetme për RFC 5322 dhe MIME, krijues mesazhesh dhe makinë gjendjesh transparente për pikat SMTP.

Dizajnuar për zinxhirin e marrjes, indeksimit dhe dorëzimit të postës; pa shprehje të rregullta, zhbën fjalët e koduara, analizon rrjedha me kufij të çfarëdoshëm bajtësh, lokalizon zhvendosjet origjinale të bashkëngjitjeve, mbrohet nga injektimi i kokave dhe heq duplikatat me dyfishimin e pikave.

## Karakteristikat

- Makinë gjendjesh me numër të kufizuar me rrjedhë të vetme, pranon blloqe me çdo madhësi bajtesh dhe prodhon të njëjtat rezultate si analizimi i paketës së plotë
- Njeh fushat e zarfit, numërimin e cikleve dhe përmbledhjen në tekst të thjeshtë; përmbledhja shkurtohet me siguri sipas kufijve të karaktereve UTF-8
- Regjiston me saktësi intervalet fillestare dhe përfundimtare të bashkëngjitjeve `multipart` me shumë nivele brenda rrjedhës origjinale të bajtëve, pa koshëruar përmbajtjen e bashkëngjitjeve
- Bllokon rreptësisht kokat individuale tepër të gjata, kufirin total të bajtëve të kokave dhe ngulitjet tepër të thella
- Zhbënie e fjalëve të koduara RFC 2047 pa shprehje të rregullta, me mbështetje për Base64, Quoted-Printable dhe mbledhjen e hapësirave midis fjalëve fqinjë
- Krijues standard për mesazhe RFC 5322, i cili bllokon injektimin e CRLF në emrat dhe vlerat e kokave
- Makinë gjendjesh pa alokim për dyfishimin dhe heqjen e duplikatave të pikave sipas SMTP RFC 5321, e cila kthen me saktësi numrin e bajtëve të konsumuar

## Shembull përdorimi

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Krijimi i një mesazhi standard RFC 5322
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Ushtroja analizuesin me rrjedhë në blloqe të vegjël
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Zhbënia e veçantë e fjalës së koduar RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Dyfishimi dhe heqja e duplikatave të pikave SMTP në të dy drejtimet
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

## Përshkrimi i ndërfaqes

- `ParserCfg`: Konfigurimi i kufijve të analizës me rrjedhë, duke përfshirë `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` dhe `max_snippet_byte`
- `MimeParser`: Makina e gjendjes për analizën me rrjedhë, ofron `new`, `feed`, `finish`
- `ParsedMail`: Rezultati i analizës, duke përfshirë `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` dhe `attachment_li`
- `AttachmentMeta`: Meta-dhënat e bashkëngjitjes, duke përfshirë `part_idx`, `file_name`, `content_type`, `disposition`, `offset` dhe `len`
- `decode_rfc2047`: Zhbënie e fjalëve të koduara RFC 2047 pa shprehje të rregullta, me shndërrime të sigurt në UTF-8, ASCII dhe ISO-8859-1
- `MailBuilder`: Krijues mesazhesh RFC 5322, mbështet `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` dhe `finish`
- `DotStuffer`: Makina e gjendjes për dyfishimin e pikave SMTP, ofron `new`, `push`, `finish`
- `DotUnstuffer`: Makina e gjendjes për heqjen e duplikatave të pikave SMTP, ofron `new`, `push`, kthen `DotStep` që tregon nëse përfundimi është arritur dhe numrin e bajtëve të konsumuar
- `Error`: Enumerimi i gabimeve, përfshin `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` dhe `InvalidDotStream`
