# drs_kdf

基于混合深度鲁棒与位反转图结构的内存困难口令哈希库，采用二维 BlaMka 轮函数与定长含盐二进制输出，并通过 [fearless_simd](https://crates.io/crates/fearless_simd) 提供跨平台安全向量加速。

## 特性

- 单线程确定性内存图：首轮使用纯数据无关的深度鲁棒与位反转图边，规避多租户共享缓存时序侧信道。
- 抗专用硬件权衡：默认混合档位在后续轮次引入数据相关访存，可选全轮纯数据无关档位。
- 定长二进制编码：固定输出 49 字节，依次为版本号、随机盐与校验摘要。
- 复用与自动清零：提供泛型工作区缓冲，退出作用域或显式调用时逐字易失清零。
- 恒定时间校验：未知版本号直接拒绝，摘要比对采用逐字节异或累加。

## 输出布局

- 偏移 0：版本字节，映射编译期块数与轮次档位。
- 偏移 1 至 17：随机盐，由操作系统安全随机源生成。
- 偏移 17 至 49：派生校验摘要，基于 [blake2](https://crates.io/crates/blake2) 的可变输出哈希提取。

## 参数档位

- `VER_V1`：默认混合档位，4 MiB 内存，三轮迭代。
- `VER_V2`：高敏混合档位，16 MiB 内存，三轮迭代。
- `VER_V1_IMHF`：全轮纯数据无关档位，4 MiB 内存，三轮迭代。

## 使用演示

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // 使用默认档位与系统随机盐计算哈希
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // 使用全轮纯数据无关档位
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // 复用自动清零的工作区缓冲执行哈希与校验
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

## 接口说明

- `hash`：使用默认档位和随机盐生成定长口令哈希。
- `hash_with_ver`：指定版本档位并生成随机盐。
- `hash_with_ver_salt`：指定版本档位与外部盐值，输出确定性结果。
- `hash_with_scratch`：复用调用方持有的工作区缓冲计算哈希。
- `verify`：恒定时间校验口令与编码哈希，未知版本返回假。
- `verify_with_scratch`：复用工作区缓冲执行恒定时间校验，档位不匹配返回假。
- `needs_rehash`：当编码版本与目标档位不一致或为未知版本时返回真。
- `Scratch`：泛型内存矩阵，支持复用、显式清零并在析构时自动清零。
