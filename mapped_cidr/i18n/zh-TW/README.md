# 雙棧地址的網段匹配

`CidrNet` 將映射為 IPv6 的 IPv4 地址與原生 IPv4 地址置於同一地址族中進行比較。建立時會清除主機位，重複檢查時只需將地址規範化並比較遮罩。解析與查詢均不分配記憶體。

## 用法

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

用 `parse` 讀取帶前綴長度的網段，也可用 `new` 傳入地址與前綴長度。映射地址的前綴長度減去 96 後必須落在 IPv4 範圍內，否則建立會失敗。`network` 與 `prefix` 回傳規範化後的結果。

`contains` 會先將待查詢地址規範化，再比較同屬的網段。因此原生 IPv6 的預設網段也不包含映射地址。需要保留原始地址族協定欄位的程式碼，應另外儲存原值。
