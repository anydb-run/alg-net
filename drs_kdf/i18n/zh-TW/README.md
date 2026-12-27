# drs_kdf

一個基於混合深度魯棒性與位反轉圖結構的記憶體困難口令雜湊函式庫，採用二維 BlaMka 輪函式與定長含鹽二進位輸出，並透過 [fearless_simd](https://crates.io/crates/fearless_simd) 提供跨平台安全向量加速。

## 功能

- 單執行緒確定性記憶體圖：第一輪使用純資料無關的深度魯棒性與位反轉圖邊，避免多租戶共用快取造成的時序旁路攻擊。
- 抗專用硬體權衡：預設混合模式會在後續輪次引入資料相關記憶體存取，也可選擇全輪純資料無關模式。
- 定長二進位編碼：輸出固定為 49 位元組，依序為版本號、隨機鹽與驗證摘要。
- 重用以及自動清零：提供泛型工作區緩衝區，離開作用域或顯式呼叫時會逐位元組易失性清零。
- 恆定時間驗證：未知版本號會直接拒絕，摘要比對則採用逐位元組異或累加。

## 輸出配置

- 偏移量 0：版本位元組，對應編譯期區塊數與輪次模式。
- 偏移量 1 至 17：隨機鹽，由作業系統的安全隨機來源產生。
- 偏移量 17 至 49：衍生驗證摘要，基於 [blake2](https://crates.io/crates/blake2) 的可變輸出雜湊提取。

## 參數模式

- `VER_V1`：預設混合模式，記憶體 4 MiB，三輪迭代。
- `VER_V2`：高敏感度混合模式，記憶體 16 MiB，三輪迭代。
- `VER_V1_IMHF`：全輪純資料無關模式，記憶體 4 MiB，三輪迭代。

## 使用範例

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // 使用預設模式與系統隨機鹽計算雜湊
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // 使用全輪純資料無關模式
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // 重用以自動清零的工作區緩衝區執行雜湊與驗證
  let salt = [7u8; SALT_LEN];
  let mut scratch = Scratch::<4096>::new();
  let reused = hash_with_scratch(password, VER_V1, salt, &mut scratch)?;
  assert!(verify_with_scratch(password, &reused, &mut scratch));
  scratch.zeroize();

  println!(
    "ver={} len={} verify={} rehash_to_v2={}",
    encoded[0],
    encoded.len(),
    verify(password, &encoded),
    needs_rehash(&encoded, VER_V2),
  );
  Ok(())
}
```

## 介面說明

- `hash`：使用預設模式與隨機鹽產生定長口令雜湊。
- `hash_with_ver`：指定版本模式並產生隨機鹽。
- `hash_with_ver_salt`：指定版本模式與外部鹽值，輸出確定性結果。
- `hash_with_scratch`：重用以呼叫方持有的工作區緩衝區計算雜湊。
- `verify`：以恆定時間驗證口令與編碼雜湊，未知版本會傳回 false。
- `verify_with_scratch`：重用以工作區緩衝區執行恆定時間驗證，模式不符則傳回 false。
- `needs_rehash`：當編碼版本與目標模式不一致，或為未知版本時傳回 true。
- `Scratch`：泛型記憶體矩陣，支援重用、顯式清零，並在析構時自動清零。
