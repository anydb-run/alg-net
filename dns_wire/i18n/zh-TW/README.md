# DNS 封包線格式編碼與解碼

`no_std` 環境下的 DNS 封包編碼解碼庫，依賴 `alloc`，不依賴 `serde` 與正規表示式。涵蓋訊息標頭、問題段、資源記錄、網域壓縮、超長文字分段與 TCP 長度前綴封幀，並在解碼階段嚴格限制壓縮指標的跳數與方向。

## 功能

- 完整支援 `A`、`AAAA`、`NS`、`CNAME`、`PTR`、`MX`、`TXT`、`SOA`、`SRV`、`TLSA`、`CAA`、`HINFO`、`OPT` 以及未知類型 `Raw`
- 網域編碼內建固定堆疊容量壓縮表，不需要堆疊上的雜湊表，且依 RFC 2782 對 `SRV` 目標網域停用壓縮
- 網域解碼強制壓縮指標嚴格向前指向，拒絕向前跳、自我引用、迴圈、跳數超限、過長標籤與過長完整名稱
- 超長 `TXT` 會自動依照字元段上限進行分割編碼，解碼時無損拼接，直接支援 RSA-2048 金鑰類記錄
- `encode_with_limit` 超過限制時會自動回滾未完成的記錄，設定 `TC` 標誌並更新各段計數
- 提供 `reverse_owner_key` 倒序小寫鍵與 `normalize_name` 規範化函數，方便有序鍵值儲存與萬用字元前綴回退
- 提供 `hinfo_rfc8482` 輔助構造功能，以及 TCP 長度前綴封幀的編碼與解碼

## 使用方式

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // 網域規範化與倒序鍵產生
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // 構造回應訊息標頭
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // 超長 TXT 自動分段編碼，並附上 RFC 8482 HINFO 與 EDNS0 OPT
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

  // 編碼解碼與 TCP 封裝
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // 限制封包長度並自動設定 TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## 介面說明

### 封包與封幀

- `Message::encode`：編碼完整的 DNS 封包，並傳回位元組陣列
- `Message::encode_with_limit`：依照位元組上限進行編碼，超過限制時回滾目前記錄、設定 `TC` 並截斷後續記錄
- `Message::decode`：驗證長度、指標安全性、各段記錄邊界與尾隨位元組後，解碼為 `Message`
- `encode_tcp_frame`：附加兩字節大端序長度前綴，拒絕空封包與過長封包
- `decode_tcp_frame_len`：讀取兩字節大端序長度前綴，拒絕截斷的前綴與零長度
- `hinfo_rfc8482`：構造 `CPU` 為 `RFC8482`、`OS` 為空的 `HINFO` 記錄有效負載

### 網域與文字

- `normalize_name`：驗證標籤與完整名稱長度，移除單一的結尾句點並轉換為 ASCII 小寫，根網域傳回空字串
- `reverse_owner_key`：依照標籤倒序輸出 ASCII 小寫位元組，並以 `\0` 分隔與結尾，根網域傳回空位元組陣列
- `encode_txt`：將任意長度的位元組切片拆分成多個帶有長度前綴的字元段，並寫入緩衝區；空輸入則寫入單一個零位元組
- `decode_txt`：讀取連續的字元段，並無損拼接成位元組陣列

### 常量與類型

- 協定常量：`HEADER_LEN`、`EDNS_UDP_MAX`、`MAX_LABEL_LEN`、`MAX_NAME_LEN`、`MAX_PTR_JUMP`、`CLASS_IN` 以及訊息標頭標誌位 `FLAG_*`
- 枚舉類型：`QType`、`RCode`、`RData`、`Error`
- 結構體：`Header`、`Question`、`ResourceRecord`、`EdnsOpt`、`Message`
