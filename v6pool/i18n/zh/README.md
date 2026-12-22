# IPv6 /64 前缀池与无状态反向域名编解码

`v6pool` 提供 IPv6 `/64` 前缀值类型、保留接口标识避让与确定性派生、`ip6.arpa.` 零分配双向编解码，以及无状态前向确认反向 DNS 主机名编解码。

默认关闭 `std` 时仍可在 `no_std` 加 `alloc` 环境中使用。核心编解码不依赖正则与序列化框架，散列统一使用 [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md)。

## 使用

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // 从地址构造 /64 前缀并清零主机位。
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("合法 IPv6 地址"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("合法网段")
  );

  // 确定性派生非保留接口标识。
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // 在栈缓冲上执行 ip6.arpa. 双向编解码。
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // 无状态正向与反向主机名双向往返。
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

## 接口说明

### Prefix64

保存大端序网络前缀字节，支持构造、包含判断与地址拼接。

- `from_octets`：从大端序字节数组构造 `/64` 前缀。
- `from_ipv6`：截取地址高 64 位并屏蔽主机位。
- `octets`：返回前缀字节数组。
- `network`：返回主机位归零的网段基地址。
- `contains`：判断地址是否归属于当前 `/64` 前缀。
- `compose`：将前缀与接口标识合成为完整 IPv6 地址。

### 保留标识避让与派生

- `is_reserved_iid`：标记子网路由器任播 `0`、默认网关 `1`、低位全零、RFC 5453 保留段、RFC 2526 子网任播段以及 IANA 以太网 EUI-64 保留段。
- `derive_iid`：结合域名编号与代数，通过 `ihash::hash64` 确定性派生非保留接口标识。
- `iid_from_seed`：将任意种子确定性映射到非保留接口标识。

### ip6.arpa. 反向域名

- `IP6_ARPA_MAX_LEN`：标准小写 `ip6.arpa.` 反向域名的固定字节长度。
- `encode_ip6_arpa`：在调用方提供的栈缓冲中写入小写反序半字节及 `.ip6.arpa.` 后缀，无堆分配。
- `decode_ip6_arpa`：大小写不敏感地解析 `ip6.arpa` 域名，允许带或不带单个尾点，拒绝非法字符、非标准半字节数与错误后缀。

### 无状态主机名编解码

采用 `v6-<16位小写hex>.<host_label>.v6.<root_base>` 格式。

- `encode_fcrdns`：校验标签与根域名的域名规范字符、非空及长度约束，归一化为小写后输出主机名。
- `decode_fcrdns`：大小写不敏感地解析主机名并允许单个尾点，校验根域名与标签后返回小写主机标签与接口标识。
