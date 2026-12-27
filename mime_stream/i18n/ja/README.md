# mime_stream

単パス・ストリーミングの RFC 5322 および MIME パーサー、メッセージ生成器、SMTP のドット透過状態マシン。

メール受信・インデックス作成・配信チェーン向け。正規表現ゼロでエンコード単語のデコード、任意のバイト境界でのストリーミング解析、添付ファイルの生オフセット特定、ヘッダーインジェクション対策、ドットの二重化による重複除去を実現。

## 特徴

- 単パス・ストリーミングの有限状態マシン。任意のバイトブロックでのフィードに対応し、出力は完全なパケット解析と一致
- エンベロープフィールド、ループカウンタ、プレーンテキスト要約を抽出。要約は UTF-8 の文字境界で安全に切り捨て
- 多階層の `multipart` 添付ファイルが元のバイトストリーム内で占める開始・終了範囲を正確に記録。添付ファイルの本文はキャッシュしない
- 長すぎる単一ヘッダー、ヘッダー全体のバイト上限、過度に深いネストを厳格にブロック
- 正規表現ゼロで RFC 2047 のエンコード単語をデコード。Base64、Quoted-Printable、および隣接する単語の空白折りたたみに対応
- RFC 5322 準拠のメッセージ生成器。ヘッダー名とヘッダー値への CRLF インジェクションをブロック
- 割り当てゼロの SMTP RFC 5321 ドット二重化・重複除去状態マシン。消費済みバイト数を正確に返す

## 使用例

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // 準拠した RFC 5322 メッセージを生成
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // 小ブロック単位でストリーミングパーサーにフィード
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 エンコード単語を独立してデコード
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP のドット二重化と重複除去を往復処理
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

## インターフェース説明

- `ParserCfg`: ストリーミング解析の上限設定。`max_header_line_byte`、`max_header_total_byte`、`max_nest_depth`、`max_snippet_byte` を含む
- `MimeParser`: ストリーミング解析の状態マシン。`new`、`feed`、`finish` を提供する
- `ParsedMail`: 解析結果。`from`、`to_li`、`cc_li`、`subject`、`date`、`message_id`、`in_reply_to`、`auto_submitted`、`received_cnt`、`snippet`、`attachment_li` を含む
- `AttachmentMeta`: 添付ファイルのメタデータ。`part_idx`、`file_name`、`content_type`、`disposition`、`offset`、`len` を含む
- `decode_rfc2047`: 正規表現ゼロで RFC 2047 のエンコード単語をデコード。UTF-8、ASCII、ISO-8859-1 の安全な変換に対応
- `MailBuilder`: RFC 5322 メッセージの生成器。`from`、`to`、`cc`、`subject`、`date`、`message_id`、`reply_to`、`references`、`received`、`header`、`body_text`、`finish` をサポート
- `DotStuffer`: SMTP のドット二重化状態マシン。`new`、`push`、`finish` を提供する
- `DotUnstuffer`: SMTP のドット重複除去状態マシン。`new`、`push` を提供し、`DotStep` を返して終了の有無と消費済みバイト数を示す
- `Error`: エラー列挙型。`HeaderTooLarge`、`HeaderLineTooLong`、`MaxNestDepth`、`CrlfInjection`、`MalformedHeader`、`MalformedMime`、`InvalidDotStream` をカバー
