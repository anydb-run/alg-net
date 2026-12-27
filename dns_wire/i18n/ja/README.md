# DNSパケットのフォーマット・エンコード/デコード

`no_std`環境向けのDNSパケットエンコード/デコードライブラリ。`alloc`に依存し、`serde`と正規表現には依存しません。メッセージヘッダー、質問セクション、リソースレコード、ドメイン名圧縮、超長テキストの分割、TCPの長さプレフィックスフレームをカバーし、デコード時に圧縮ポインターのジャンプ回数と方向を厳格に制限します。

## 機能

- `A`、`AAAA`、`NS`、`CNAME`、`PTR`、`MX`、`TXT`、`SOA`、`SRV`、`TLSA`、`CAA`、`HINFO`、`OPT`、および未知のタイプ`Raw`を完全にサポート
- ドメイン名エンコード用に固定スタック容量の圧縮テーブルを組み込み、ヒープ上のハッシュテーブルを不要にします。また、RFC 2782に従い`SRV`のターゲットドメイン名に対する圧縮を無効化します
- ドメイン名デコード時に、圧縮ポインターが厳格に前方を参照することを強制し、前方ジャンプ、自己参照、ループ、ジャンプ回数の超過、超長ラベル、超長完全名を拒否します
- 超長`TXT`は文字セグメントの上限に基づいて自動的に分割・エンコードされ、デコード時にはロスなく結合されるため、RSA-2048公開鍵などのレコードを直接サポートします
- `encode_with_limit`は上限を超えた場合、不完全なレコードを自動的にロールバックし、`TC`フラグを設定して各セグメントのカウントを更新します
- `reverse_owner_key`（逆順小文字キー）と`normalize_name`（正規化関数）を提供し、順序付きキー値ストレージやワイルドカード接頭辞のフォールバックを容易にします
- `hinfo_rfc8482`（補助構築関数）とTCPの長さプレフィックスフレームのエンコード/デコードを提供します

## 使用例

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // ドメイン名の正規化と逆順キーの生成
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // 応答メッセージヘッダーの構築
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // 超長TXTの自動分割エンコード。RFC 8482 HINFOとEDNS0 OPTを付加
  let dkim = format!("v=DKIM1; k=rsa; p={}", "A".repeat(382));
  let msg = Message {
    header,
    question_li: vec![Question {
      name: owner.clone(),
      qtype: QType::A.code(),
      qclass: CLASS_IN,
    }],
    answer_li: vec![
      ResourceRecord {
        name: owner.clone(),
        rclass: CLASS_IN,
        ttl: 300,
        rdata: RData::A([93, 184, 216, 34]),
      },
      ResourceRecord {
        name: "default._domainkey.example.com".to_owned(),
        rclass: CLASS_IN,
        ttl: 300,
        rdata: RData::Txt(dkim.into_bytes()),
      },
      ResourceRecord {
        name: owner,
        rclass: CLASS_IN,
        ttl: 3600,
        rdata: hinfo_rfc8482(),
      },
    ],
    authority_li: Vec::new(),
    additional_li: vec![ResourceRecord::opt(
      EDNS_UDP_MAX,
      0x0000_8000,
      vec![EdnsOpt {
        code: 10,
        data: vec![1, 2, 3, 4],
      }],
    )],
  };

  // エンコード/デコードとTCPフレームのカプセル化
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // パケット長を制限し、自動的にTCフラグを設定
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## インターフェース説明

### パケットとフレーム

- `Message::encode`：完全なDNSパケットをエンコードし、バイト配列を返します
- `Message::encode_with_limit`：バイト上限に従ってエンコードし、上限を超えた場合は現在のレコードをロールバック、`TC`フラグを設定し、以降のレコードを切り捨てます
- `Message::decode`：長さ、ポインターの安全性、各レコードの境界、および末尾のバイトを検証した後、`Message`としてデコードします
- `encode_tcp_frame`：2バイトのビッグエンディアン形式の長さプレフィックスを追加します。空のパケットや超長パケットは拒否します
- `decode_tcp_frame_len`：2バイトのビッグエンディアン形式の長さプレフィックスを読み取ります。途中で途切れたプレフィックスや長さがゼロの場合は拒否します
- `hinfo_rfc8482`：`CPU`が`RFC8482`、`OS`が空の`HINFO`レコードペイロードを構築します

### ドメイン名とテキスト

- `normalize_name`：ラベルと完全名の長さを検証し、末尾の単一ドットを除去してASCII小文字に変換します。ルートドメイン名は空文字列を返します
- `reverse_owner_key`：ラベルを逆順にASCII小文字のバイトで出力し、`\0`で区切り、末尾にも`\0`を付けます。ルートドメイン名は空のバイト配列を返します
- `encode_txt`：任意の長さのバイトスライスを、長さプレフィックス付きの複数の文字セグメントに分割してバッファに書き込みます。空の入力の場合は単一のゼロバイトを書き込みます
- `decode_txt`：連続する文字セグメントを読み取り、ロスなく結合してバイト配列を生成します

### 定数と型

- プロトコル定数：`HEADER_LEN`、`EDNS_UDP_MAX`、`MAX_LABEL_LEN`、`MAX_NAME_LEN`、`MAX_PTR_JUMP`、`CLASS_IN`、およびメッセージヘッダーフラグ`FLAG_*`
- 列挙型：`QType`、`RCode`、`RData`、`Error`
- 構造体：`Header`、`Question`、`ResourceRecord`、`EdnsOpt`、`Message`
