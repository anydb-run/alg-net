# Ngăn tiền tố IPv6 /64 và mã hóa/giải mã tên miền ngược không trạng thái

`v6pool` cung cấp kiểu giá trị tiền tố IPv6 `/64`, tránh các định danh giao diện được bảo lưu và suy ra một cách xác định, mã hóa/giải mã hai chiều `ip6.arpa.` không cấp phát, cũng như mã hóa/giải mã tên máy chủ DNS ngược có xác nhận xuôi và không trạng thái.

Khi tắt `std` mặc định, vẫn có thể sử dụng trong môi trường `no_std` kèm `alloc`. Phần mã hóa/giải mã cốt lõi không phụ thuộc vào biểu thức chính quy hay framework tuần tự hóa; hàm băm thống nhất sử dụng [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Cách sử dụng

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Xây dựng tiền tố /64 từ địa chỉ và xóa các bit máy chủ.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("địa chỉ IPv6 hợp lệ"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("mạng con hợp lệ")
  );

  // Suy ra định danh giao diện không được bảo lưu một cách xác định.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Thực hiện mã hóa/giải mã hai chiều ip6.arpa. trên vùng đệm ngăn xếp.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Chuyển đổi hai chiều không trạng thái giữa tên máy chủ xuôi và ngược.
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

## Mô tả giao diện

### Prefix64

Lưu giữ các byte tiền tố mạng theo thứ tự big-endian, hỗ trợ xây dựng, kiểm tra bao hàm và nối địa chỉ.

- `from_octets`: Xây dựng tiền tố `/64` từ mảng byte big-endian.
- `from_ipv6`: Cắt 64 bit cao của địa chỉ và che các bit máy chủ.
- `octets`: Trả về mảng byte của tiền tố.
- `network`: Trả về địa chỉ cơ sở của mạng con với các bit máy chủ được đặt về không.
- `contains`: Kiểm tra xem địa chỉ có thuộc tiền tố `/64` hiện tại hay không.
- `compose`: Hợp nhất tiền tố và định danh giao diện thành địa chỉ IPv6 hoàn chỉnh.

### Tránh và suy ra định danh được bảo lưu

- `is_reserved_iid`: Đánh dấu các định danh được bảo lưu bao gồm anycast bộ định tuyến mạng con `0`, cổng mặc định `1`, các bit thấp toàn không, vùng bảo lưu theo RFC 5453, vùng anycast mạng con theo RFC 2526 và vùng bảo lưu EUI-64 Ethernet của IANA.
- `derive_iid`: Kết hợp số hiệu tên miền và đại số, suy ra một cách xác định định danh giao diện không được bảo lưu thông qua `ihash::hash64`.
- `iid_from_seed`: Ánh xạ một cách xác định bất kỳ hạt giống nào thành định danh giao diện không được bảo lưu.

### Tên miền ngược ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Độ dài byte cố định của tên miền ngược `ip6.arpa.` viết thường theo chuẩn.
- `encode_ip6_arpa`: Ghi các nửa byte đảo ngược viết thường và hậu tố `.ip6.arpa.` vào vùng đệm ngăn xếp do bên gọi cung cấp, không cấp phát heap.
- `decode_ip6_arpa`: Phân tích tên miền `ip6.arpa` không phân biệt chữ hoa chữ thường, cho phép có hoặc không có một dấu chấm cuối, đồng thời từ chối các ký tự không hợp lệ, số nửa byte không chuẩn và hậu tố sai.

### Mã hóa/giải mã tên máy chủ không trạng thái

Sử dụng định dạng `v6-<16位小写hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: Kiểm tra các ký tự hợp lệ theo quy chuẩn tên miền, điều kiện không rỗng và độ dài của các nhãn cùng tên miền gốc, sau đó chuẩn hóa thành chữ thường và xuất ra tên máy chủ.
- `decode_fcrdns`: Phân tích tên máy chủ không phân biệt chữ hoa chữ thường và cho phép một dấu chấm cuối, sau khi kiểm tra tên miền gốc và các nhãn sẽ trả về nhãn máy chủ viết thường và định danh giao diện.
