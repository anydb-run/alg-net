# mime_stream

单遍流式 RFC 5322 与 MIME 解析器、报文构造器与 SMTP 点号透明状态机。

面向邮件接收、索引与投递链路，零正则实现编码词解码、任意字节边界流式解析、附件原始偏移定位、头注入防护与点号加倍去重。

## 特性

- 单遍流式有限状态机，支持任意字节分块喂入，输出与整包解析一致
- 提取信封字段、循环计数与纯文本摘要，摘要按 UTF-8 字符边界安全截断
- 精确记录多级 `multipart` 附件在原始字节流中的起止区间，不缓存附件正文
- 严格拦截超长单头、超总头字节上限与超深嵌套
- 零正则 RFC 2047 编码词解码，支持 Base64、Quoted-Printable 与相邻词空白折叠
- 规范 RFC 5322 报文构造器，拦截头名与头值中的 CRLF 注入
- 零分配 SMTP RFC 5321 点号加倍与去重状态机，精确返回已消费字节数

## 使用演示

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // 构造规范的 RFC 5322 报文
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // 按小块流式喂入解析器
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // 独立解码 RFC 2047 编码词
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP 点号加倍与去重往返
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

## 接口说明

- `ParserCfg`：流式解析上限配置，包含 `max_header_line_byte`、`max_header_total_byte`、`max_nest_depth` 与 `max_snippet_byte`
- `MimeParser`：流式解析状态机，提供 `new`、`feed`、`finish`
- `ParsedMail`：解析结果，包含 `from`、`to_li`、`cc_li`、`subject`、`date`、`message_id`、`in_reply_to`、`auto_submitted`、`received_cnt`、`snippet` 与 `attachment_li`
- `AttachmentMeta`：附件元数据，包含 `part_idx`、`file_name`、`content_type`、`disposition`、`offset` 与 `len`
- `decode_rfc2047`：零正则解码 RFC 2047 编码词，支持 UTF-8、ASCII 与 ISO-8859-1 安全转换
- `MailBuilder`：RFC 5322 报文构造器，支持 `from`、`to`、`cc`、`subject`、`date`、`message_id`、`reply_to`、`references`、`received`、`header`、`body_text` 与 `finish`
- `DotStuffer`：SMTP 点号加倍状态机，提供 `new`、`push`、`finish`
- `DotUnstuffer`：SMTP 点号去重状态机，提供 `new`、`push`，返回 `DotStep` 指示是否结束及已消费字节数
- `Error`：错误枚举，涵盖 `HeaderTooLarge`、`HeaderLineTooLong`、`MaxNestDepth`、`CrlfInjection`、`MalformedHeader`、`MalformedMime` 与 `InvalidDotStream`
