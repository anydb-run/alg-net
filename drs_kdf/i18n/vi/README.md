# drs_kdf

Thư viện băm mật khẩu khó trong bộ nhớ dựa trên đồ thị đảo bit và độ sâu bền vững, sử dụng hàm vòng BlaMka hai chiều và đầu ra nhị phân có muối với độ dài cố định, đồng thời cung cấp tăng tốc vector an toàn đa nền tảng thông qua [fearless_simd](https://crates.io/crates/fearless_simd).

## Tính năng

- Đồ thị bộ nhớ tất định đơn luồng: Vòng đầu tiên sử dụng các cạnh đồ thị đảo bit và độ sâu bền vững hoàn toàn độc lập với dữ liệu, nhằm tránh các kênh phụ thuộc thời gian do bộ nhớ đệm chia sẻ giữa nhiều người dùng.
- Cân bằng chống lại phần cứng chuyên dụng: Chế độ hỗn hợp mặc định đưa các truy cập bộ nhớ phụ thuộc dữ liệu vào các vòng sau, đồng thời cho phép chọn chế độ hoàn toàn độc lập với dữ liệu cho tất cả các vòng.
- Mã hóa nhị phân độ dài cố định: Đầu ra cố định 49 byte, lần lượt gồm phiên bản, muối ngẫu nhiên và bản tóm tắt kiểm tra.
- Tái sử dụng và xóa tự động: Cung cấp bộ đệm vùng làm việc tổng quát, xóa từng từ một khi thoát khỏi phạm vi hoặc khi gọi hàm xóa tường minh.
- Kiểm tra trong thời gian hằng số: Phiên bản không xác định sẽ bị từ chối ngay lập tức, việc so sánh bản tóm tắt sử dụng phép XOR lũy kế theo từng byte.

## Bố cục đầu ra

- Độ lệch 0: Byte phiên bản, ánh xạ số khối và chế độ vòng tại thời điểm biên dịch.
- Độ lệch 1 đến 17: Muối ngẫu nhiên, được tạo từ nguồn ngẫu nhiên an toàn của hệ điều hành.
- Độ lệch 17 đến 49: Bản tóm tắt kiểm tra được dẫn xuất, trích xuất từ hàm băm đầu ra biến đổi của [blake2](https://crates.io/crates/blake2).

## Các chế độ tham số

- `VER_V1`: Chế độ hỗn hợp mặc định, bộ nhớ 4 MiB, ba vòng lặp.
- `VER_V2`: Chế độ hỗn hợp nhạy cảm cao, bộ nhớ 16 MiB, ba vòng lặp.
- `VER_V1_IMHF`: Chế độ hoàn toàn độc lập với dữ liệu cho tất cả các vòng, bộ nhớ 4 MiB, ba vòng lặp.

## Ví dụ sử dụng

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Tính toán băm bằng chế độ mặc định và muối ngẫu nhiên của hệ thống
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Sử dụng chế độ hoàn toàn độc lập với dữ liệu cho tất cả các vòng
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Tái sử dụng bộ đệm vùng làm việc được xóa tự động để thực hiện băm và kiểm tra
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

## Mô tả giao diện

- `hash`: Tạo băm mật khẩu độ dài cố định bằng chế độ mặc định và muối ngẫu nhiên.
- `hash_with_ver`: Chỉ định chế độ phiên bản và tạo muối ngẫu nhiên.
- `hash_with_ver_salt`: Chỉ định chế độ phiên bản và giá trị muối từ bên ngoài, cho ra kết quả tất định.
- `hash_with_scratch`: Tái sử dụng bộ đệm vùng làm việc do bên gọi sở hữu để tính toán băm.
- `verify`: Kiểm tra mật khẩu và băm được mã hóa trong thời gian hằng số, trả về false nếu phiên bản không xác định.
- `verify_with_scratch`: Tái sử dụng bộ đệm vùng làm việc để thực hiện kiểm tra trong thời gian hằng số, trả về false nếu chế độ không khớp.
- `needs_rehash`: Trả về true khi phiên bản được mã hóa không khớp với chế độ mục tiêu hoặc là phiên bản không xác định.
- `Scratch`: Ma trận bộ nhớ tổng quát, hỗ trợ tái sử dụng, xóa tường minh và tự động xóa khi hủy cấu trúc.
