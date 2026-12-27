# IPv6 /64 前綴池與無狀態反向域名編解碼

`v6pool` 提供 IPv6 `/64` 前綴值類型、保留介面識別符避讓與確定性衍生、`ip6.arpa.` 零配發雙向編解碼，以及無狀態正向確認反向 DNS 主機名編解碼。

預設關閉 `std` 時仍可在 `no_std` 加 `alloc` 環境中使用。核心編解碼不依賴正規表示式與序列化框架，雜湊統一使用 [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md)。

## 使用

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // 從位址構造 /64 前綴並清零主機位。
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("合法 IPv6 位址"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("合法網段")
  );

  // 確定性衍生非保留介面識別符。
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // 在堆疊緩衝上執行 ip6.arpa. 雙向編解碼。
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // 無狀態正向與反向主機名雙向往返。
  let fqdn = encode_fcrdns(iid, "mx1", "example.com")?;
  assert_eq!(
    decode_fcrdns(&fqdn, "example.com"),
    Some(("mx1".into(), iid))
  );

  println!("addr={addr}");
  println!("arpa={arpa}");
  println!("fqdn={fqdn}");
  Ok(())
}
```

## 介面說明

### Prefix64

儲存大端序網路前綴位元組，支援構造、包含判斷與位址拼接。

- `from_octets`：從大端序位元組陣列構造 `/64` 前綴。
- `from_ipv6`：截取位址高 64 位並屏蔽主機位。
- `octets`：傳回前綴位元組陣列。
- `network`：傳回主機位歸零的網段基礎位址。
- `contains`：判斷位址是否屬於當前 `/64` 前綴。
- `compose`：將前綴與介面識別符合成完整 IPv6 位址。

### 保留識別符避讓與衍生

- `is_reserved_iid`：標記子網路由器任播 `0`、預設閘道 `1`、低位全零、RFC 5453 保留段、RFC 2526 子網任播段以及 IANA 乙太網 EUI-64 保留段。
- `derive_iid`：結合域名編號與代數，透過 `ihash::hash64` 確定性衍生非保留介面識別符。
- `iid_from_seed`：將任意種子確定性映射到非保留介面識別符。

### ip6.arpa. 反向域名

- `IP6_ARPA_MAX_LEN`：標準小寫 `ip6.arpa.` 反向域名的固定位元組長度。
- `encode_ip6_arpa`：在呼叫方提供的堆疊緩衝中寫入小寫反序半位元組及 `.ip6.arpa.` 字尾，無堆疊配發。
- `decode_ip6_arpa`：大小寫不敏感地解析 `ip6.arpa` 域名，允許帶或不帶單個結尾點，拒絕非法字元、非標準半位元組數與錯誤字尾。

### 無狀態主機名編解碼

採用 `v6-<16位小寫hex>.<host_label>.v6.<root_base>` 格式。

- `encode_fcrdns`：驗證標籤與根域名的域名規範字元、非空及長度約束，歸一化為小寫後輸出主機名。
- `decode_fcrdns`：大小寫不敏感地解析主機名並允許單個結尾點，驗證根域名與標籤後傳回小寫主機標籤與介面識別符。
