# 双栈地址的网段匹配

`CidrNet` 把映射为 IPv6 的 IPv4 地址和原生 IPv4 地址放在同一地址族里比较。构造时清除主机位，重复检查时只需归一化地址和比较掩码。解析与查询均不分配内存。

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

用 `parse` 读取带前缀长度的网段，也可以用 `new` 传入地址和前缀长度。映射地址的前缀长度减去 96 后必须落在 IPv4 范围内，否则构造失败。`network` 与 `prefix` 返回归一化结果。

`contains` 先归一化待查地址，再比较同族网段。因此原生 IPv6 默认网段也不包含映射地址。需要保留原始地址族的协议字段应另行保存原值。
