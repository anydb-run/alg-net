# mime_stream

單遍流式 RFC 5322 與 MIME 解析器、訊息建構器與 SMTP 點號透明狀態機。

針對郵件接收、索引與投遞鏈路，以零正則方式實現編碼詞解碼、任意位元組邊界流式解析、附件原始偏移定位、標頭注入防護與點號加倍去重。

## 功能

- 單遍流式有限狀態機，支援以任意位元組區塊供入，輸出與完整封包解析結果一致
- 擷取信封欄位、循環計數與純文字摘要，摘要會沿 UTF-8 字元邊界安全截斷
- 精確記錄多階層 `multipart` 附件在原始位元組流中的起始與結束區間，不快取附件正文
- 嚴格攔截超長單一標頭、總標頭位元組上限與過深嵌套
- 以零正則方式解碼 RFC 2047 編碼詞，支援 Base64、Quoted-Printable 以及相鄰詞語的空白折疊
- 符合規範的 RFC 5322 訊息建構器，攔截標頭名稱與標頭值中的 CRLF 注入
- 零配發 SMTP RFC 5321 點號加倍與去重狀態機，精確傳回已消耗位元組數

## 使用範例

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // 建構符合規範的 RFC 5322 訊息
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // 以區塊流式供入解析器
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // 獨立解碼 RFC 2047 編碼詞
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP 點號加倍與去重往返處理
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

## 介面說明

- `ParserCfg`：流式解析上限設定，包含 `max_header_line_byte`、`max_header_total_byte`、`max_nest_depth` 與 `max_snippet_byte`
- `MimeParser`：流式解析狀態機，提供 `new`、`feed`、`finish`
- `ParsedMail`：解析結果，包含 `from`、`to_li`、`cc_li`、`subject`、`date`、`message_id`、`in_reply_to`、`auto_submitted`、`received_cnt`、`snippet` 與 `attachment_li`
- `AttachmentMeta`：附件原數據，包含 `part_idx`、`file_name`、`content_type`、`disposition`、`offset` 與 `len`
- `decode_rfc2047`：以零正則方式解碼 RFC 2047 編碼詞，支援 UTF-8、ASCII 與 ISO-8859-1 的安全轉換
- `MailBuilder`：RFC 5322 訊息建構器，支援 `from`、`to`、`cc`、`subject`、`date`、`message_id`、`reply_to`、`references`、`received`、`header`、`body_text` 與 `finish`
- `DotStuffer`：SMTP 點號加倍狀態機，提供 `new`、`push`、`finish`
- `DotUnstuffer`：SMTP 點號去重狀態機，提供 `new`、`push`，並傳回 `DotStep` 以指示是否結束以及已消耗位元組數
- `Error`：錯誤枚舉，涵蓋 `HeaderTooLarge`、`HeaderLineTooLong`、`MaxNestDepth`、`CrlfInjection`、`MalformedHeader`、`MalformedMime` 與 `InvalidDotStream`
