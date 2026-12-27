# Khớp mạng cho địa chỉ hai ngăn xếp

`CidrNet` đặt các địa chỉ IPv4 được ánh xạ sang IPv6 và các địa chỉ IPv4 gốc vào cùng một họ địa chỉ để so sánh. Khi xây dựng, các bit máy chủ được xóa; khi kiểm tra lặp lại, chỉ cần chuẩn hóa địa chỉ và so sánh mặt nạ. Cả phân tích và truy vấn đều không cấp phát bộ nhớ.

## Cách sử dụng

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Dùng `parse` để đọc một mạng có độ dài tiền tố, hoặc dùng `new` để truyền địa chỉ và độ dài tiền tố. Độ dài tiền tố của địa chỉ được ánh xạ sau khi trừ đi 96 phải nằm trong phạm vi IPv4, nếu không quá trình xây dựng sẽ thất bại. `network` và `prefix` trả về kết quả đã chuẩn hóa.

`contains` trước tiên chuẩn hóa địa chỉ cần kiểm tra, sau đó so sánh với mạng cùng họ. Do đó, mạng mặc định của IPv6 gốc cũng không chứa các địa chỉ được ánh xạ. Các trường giao thức cần giữ nguyên họ địa chỉ gốc phải được lưu giá trị ban đầu riêng biệt.
