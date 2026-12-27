# mail_auth_core

Thư viện nguyên ngữ xác thực email hoàn toàn không có IO, bao gồm máy trạng thái từng bước DKIM, SPF và phân tích, đối chiếu chính sách DMARC, không phụ thuộc vào biểu thức chính quy hay serde.

## Năng lực cốt lõi

- Khóa và chữ ký DKIM: hỗ trợ RSA-2048-SHA256 và Ed25519-SHA256, khóa riêng RSA có thể mã hóa cô đọng thành cặp số nguyên tố big-endian `p || q` cố định 256 byte và khôi phục không mất dữ liệu theo cả hai chiều
- Chuẩn hóa và xác minh chữ ký DKIM: phân tích đầu chữ ký mà không dùng biểu thức chính quy, hỗ trợ chuẩn hóa tiêu đề và thân kiểu `relaxed` và `simple`, khôi phục tiêu đề đã gập, lựa chọn tiêu đề trùng tên từ dưới lên, cũng như xác minh bằng TXT hoặc byte khóa công khai thô
- Máy trạng thái từng bước SPF: điều khiển cơ chế `v=spf1` và đánh giá các bộ sửa đổi mà không có IO, thực thi nghiêm ngặt tối đa 10 lần truy vấn cơ chế DNS và tối đa 2 lần truy vấn rỗng trước khi ngắt mạch
- Phân tích và đối chiếu chính sách DMARC: phân tích các nhãn `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`, hỗ trợ đối chiếu miền tổ chức kiểu nghiêm ngặt và lỏng lẻo cùng hàm trích xuất miền tổ chức tùy chỉnh
- Tùy chỉnh tính năng theo nhu cầu: hỗ trợ mặc định `send` + `verify`, cũng có thể chỉ bật riêng `send` hoặc `verify`

## Minh họa sử dụng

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

  // 1. Xuất và khôi phục dạng cô đọng (p, q) của RSA-2048 cùng chu trình ký và xác minh DKIM
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Chu trình ký và xác minh Ed25519
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. Máy trạng thái từng bước SPF không có IO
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

  // 4. Phân tích chính sách DMARC và xác định kết quả đối chiếu
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
