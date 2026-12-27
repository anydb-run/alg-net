# mail_auth_core

IO を一切行わないメール認証プリミティブライブラリ。DKIM、SPF のステップ状状態機械、DMARC のポリシー解析とアライメントを網羅し、正規表現や serde に依存しません。

## 主な機能

- DKIM の鍵と署名：RSA-2048-SHA256 と Ed25519-SHA256 に対応。RSA の秘密鍵は、固定 256 バイトのビッグエンディアン素数 `p || q` としてコンパクトにエンコードでき、双方向にロスなく復元可能
- DKIM の正規化と署名検証：正規表現を使わずに署名ヘッダーを解析。`relaxed` と `simple` のヘッダー・ボディ正規化、折り返しヘッダーの復元、ボトムアップでの重複ヘッダー選択、TXT 形式および生の公開鍵バイトによる署名検証に対応
- SPF のステップ状状態機械：IO を行わずに `v=spf1` のメカニズムと修飾子の評価を駆動。最大 10 回の DNS メカニズムクエリおよび最大 2 回の空クエリによる停止を厳格に実行
- DMARC のポリシー解析とアライメント：`p`、`sp`、`adkim`、`aspf`、`pct`、`rua`、`ruf` タグを解析。厳格および緩やかな組織ドメインアライメントと、カスタムの組織ドメイン抽出関数に対応
- 機能の必要に応じた切り出し：デフォルトで `send` と `verify` をサポート。`send` または `verify` のみを個別に有効にすることも可能

## 使用例

```rust
use std::net::{IpAddr, Ipv4Addr};

use mail_auth_core::{
  DkimKey, DkimSigner, DmarcPolicy, RsaKeyPair, SpfDnsAnswer, SpfEval, SpfQueryKind, SpfStep,
  ed25519_from_seed, rsa_pq_from_bytes, rsa_pq_to_bytes, verify_dkim_msg,
};

fn run() -> mail_auth_core::Result<()> {
  let raw_msg = b"From: alice@mail.example.com\r\n\
To: bob@example.org\r\n\
Subject: Hello\r\n\
\r\n\
Plain message body.  \r\n\r\n";

  // 1. RSA-2048 のコンパクト (p, q) のエクスポート・復元と DKIM 署名・検証の往復
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 の署名・検証の往復
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF の IO を伴わないステップ状状態機械
  let client_ip = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 12));
  let mut spf = SpfEval::new(client_ip, "example.com");
  let spf_outcome = loop {
    match spf.step() {
      SpfStep::NeedDns { qtype, name } => {
        let answer = match (qtype, name.as_str()) {
          (SpfQueryKind::Txt, "example.com") => {
            SpfDnsAnswer::Txt(vec!["v=spf1 ip4:198.51.100.0/24 -all".to_owned()])
          }
          _ => SpfDnsAnswer::NotFound,
        };
        spf.feed_dns(answer);
      }
      SpfStep::Done(outcome) => break outcome,
    }
  };
  println!("SPF outcome: {spf_outcome:?}");

  // 4. DMARC のポリシー解析とアライメント判定
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
