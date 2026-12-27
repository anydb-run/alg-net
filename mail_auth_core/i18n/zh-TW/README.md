# mail_auth_core

純無 IO 的郵件認證原語庫，涵蓋 DKIM、SPF 步進狀態機與 DMARC 政策解析對齊，不依賴正規表示式與 serde。

## 核心能力

- DKIM 金鑰與簽名：支援 RSA-2048-SHA256 與 Ed25519-SHA256，RSA 私鑰可緊湊編碼為固定 256 位元組大端素數 `p || q` 並雙向無損還原
- DKIM 規範化與驗簽：零正規解析簽名標頭，支援 `relaxed` 與 `simple` 標頭與內容規範化、折疊標頭還原、由底向上重名標頭選擇以及 TXT / 原始公開金鑰位元組驗簽
- SPF 步進狀態機：無 IO 驅動 `v=spf1` 機制與修飾符求值，嚴格執行最多 10 次 DNS 機制查詢與最多 2 次空查詢熔斷
- DMARC 政策解析與對齊：解析 `p`、`sp`、`adkim`、`aspf`、`pct`、`rua`、`ruf` 標籤，支援嚴格與寬鬆組織網域對齊及自訂組織網域擷取函式
- 功能按需裁減：支援預設 `send` + `verify`，也可單獨啟用 `send` 或 `verify`

## 使用範例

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

  // 1. RSA-2048 緊湊 (p, q) 匯出還原與 DKIM 簽驗往返
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 簽驗往返
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF 無 IO 步進狀態機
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

  // 4. DMARC 政策解析與對齊判定
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
