# DNS 报文线格式编解码

`no_std` 环境的 DNS 报文编解码库，依赖 `alloc`，不依赖 `serde` 与正则表达式。覆盖消息头、问题段、资源记录、域名压缩、超长文本分段与 TCP 长度前缀帧，并在解码阶段严格限制压缩指针跳数与方向。

## 特性

- 完整支持 `A`、`AAAA`、`NS`、`CNAME`、`PTR`、`MX`、`TXT`、`SOA`、`SRV`、`TLSA`、`CAA`、`HINFO`、`OPT` 与未知类型 `Raw`
- 域名编码内置固定栈容量压缩表，无需堆上哈希表，且按 RFC 2782 对 `SRV` 目标域名禁用压缩
- 域名解码强制压缩指针严格前向回指，拒绝前跳、自引用、环路、超限跳数、超长标签与超长全名
- 超长 `TXT` 自动按字符段上限拆分编码，解码时无损拼接，直接支撑 RSA-2048 公钥类记录
- `encode_with_limit` 超限时自动回滚未完整记录，置位 `TC` 标志并更新各段计数
- 提供 `reverse_owner_key` 倒序小写键与 `normalize_name` 归一化函数，便于有序键值存储与通配符前缀回退
- 提供 `hinfo_rfc8482` 辅助构造与 TCP 长度前缀帧编解码

## 使用

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // 域名归一化与倒序键生成
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // 构造响应消息头
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // 超长 TXT 自动分段编码，附带 RFC 8482 HINFO 与 EDNS0 OPT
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

  // 编解码与 TCP 帧封装
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // 限制报文长度并自动置位 TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## 接口说明

### 报文与帧

- `Message::encode`：编码完整 DNS 报文并返回字节数组
- `Message::encode_with_limit`：按字节上限编码，超限时回滚当前记录、置位 `TC` 并截断后续记录
- `Message::decode`：校验长度、指针安全性、各段记录边界及尾随字节后解码为 `Message`
- `encode_tcp_frame`：附加两字节大端长度前缀，拒绝空报文与超长报文
- `decode_tcp_frame_len`：读取两字节大端长度前缀，拒绝截断前缀与零长度
- `hinfo_rfc8482`：构造 `CPU` 为 `RFC8482`、`OS` 为空的 `HINFO` 记录载荷

### 域名与文本

- `normalize_name`：校验标签与全名长度，去除单个尾点并转为 ASCII 小写，根域名返回空串
- `reverse_owner_key`：按标签倒序输出 ASCII 小写字节并以 `\0` 分隔和结尾，根域名返回空字节数组
- `encode_txt`：将任意长度字节切片拆分为多个长度前缀字符段并写入缓冲区，空输入写入单个零字节
- `decode_txt`：读取连续字符段并无损拼接为字节数组

### 常量与类型

- 协议常量：`HEADER_LEN`、`EDNS_UDP_MAX`、`MAX_LABEL_LEN`、`MAX_NAME_LEN`、`MAX_PTR_JUMP`、`CLASS_IN` 及消息头标志位 `FLAG_*`
- 枚举类型：`QType`、`RCode`、`RData`、`Error`
- 结构体：`Header`、`Question`、`ResourceRecord`、`EdnsOpt`、`Message`
