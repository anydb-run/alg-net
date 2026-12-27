# Mã hóa và giải mã định dạng dòng của gói tin DNS

Thư viện mã hóa và giải mã gói tin DNS cho môi trường `no_std`, phụ thuộc vào `alloc`, không phụ thuộc vào `serde` và biểu thức chính quy. Hỗ trợ đầy đủ phần đầu gói tin, phần câu hỏi, bản ghi tài nguyên, nén tên miền, phân đoạn văn bản siêu dài và khung tiền tố độ dài TCP, đồng thời giới hạn nghiêm ngặt số bước nhảy và hướng của con trỏ nén trong giai đoạn giải mã.

## Tính năng

- Hỗ trợ đầy đủ các loại `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` và loại chưa xác định `Raw`
- Bảng nén tích hợp sẵn với dung lượng ngăn xếp cố định cho việc mã hóa tên miền, không cần bảng băm trên heap, đồng thời vô hiệu hóa nén đối với tên miền mục tiêu của `SRV` theo RFC 2782
- Giải mã tên miền bắt buộc con trỏ nén phải trỏ ngược về phía trước một cách nghiêm ngặt, từ chối các bước nhảy về trước, tham chiếu đến chính nó, vòng lặp, số bước nhảy vượt giới hạn, nhãn siêu dài và tên đầy đủ siêu dài
- `TXT` siêu dài tự động được phân đoạn và mã hóa theo giới hạn ký tự mỗi đoạn, khi giải mã sẽ được nối lại không mất dữ liệu, trực tiếp hỗ trợ các bản ghi khóa công khai RSA-2048
- `encode_with_limit` tự động hoàn tác các bản ghi chưa hoàn chỉnh khi vượt giới hạn, đặt cờ `TC` và cập nhật số lượng của từng đoạn
- Cung cấp `reverse_owner_key` để tạo khóa viết thường theo thứ tự ngược và `normalize_name` để chuẩn hóa tên, thuận tiện cho việc lưu trữ khóa-giá trị có thứ tự và lùi lại về tiền tố ký tự đại diện
- Cung cấp `hinfo_rfc8482` để hỗ trợ xây dựng và mã hóa/giải mã khung tiền tố độ dài TCP

## Cách sử dụng

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Chuẩn hóa tên miền và tạo khóa viết thường ngược
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Xây dựng phần đầu gói tin phản hồi
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Mã hóa tự động phân đoạn TXT siêu dài, kèm theo HINFO theo RFC 8482 và EDNS0 OPT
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

  // Mã hóa, giải mã và đóng gói khung TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Giới hạn độ dài gói tin và tự động đặt cờ TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Giải thích giao diện

### Gói tin và khung

- `Message::encode`: Mã hóa toàn bộ gói tin DNS và trả về mảng byte
- `Message::encode_with_limit`: Mã hóa theo giới hạn byte, khi vượt giới hạn sẽ hoàn tác bản ghi hiện tại, đặt cờ `TC` và cắt ngắn các bản ghi tiếp theo
- `Message::decode`: Xác minh độ dài, tính an toàn của con trỏ, ranh giới của từng bản ghi và các byte thừa ở cuối, sau đó giải mã thành `Message`
- `encode_tcp_frame`: Thêm tiền tố độ dài hai byte định dạng big-endian, từ chối gói tin rỗng và gói tin siêu dài
- `decode_tcp_frame_len`: Đọc tiền tố độ dài hai byte định dạng big-endian, từ chối tiền tố bị cắt ngắn và độ dài bằng không
- `hinfo_rfc8482`: Xây dựng phần tải của bản ghi `HINFO` với `CPU` là `RFC8482` và `OS` rỗng

### Tên miền và văn bản

- `normalize_name`: Xác minh độ dài của nhãn và tên đầy đủ, loại bỏ dấu chấm cuối cùng duy nhất và chuyển sang chữ thường ASCII, tên miền gốc trả về chuỗi rỗng
- `reverse_owner_key`: Xuất các byte chữ thường ASCII theo thứ tự ngược của nhãn, phân tách và kết thúc bằng `\0`, tên miền gốc trả về mảng byte rỗng
- `encode_txt`: Chia lát cắt byte có độ dài bất kỳ thành nhiều đoạn ký tự có tiền tố độ dài và ghi vào bộ đệm, đầu vào rỗng sẽ ghi một byte không duy nhất
- `decode_txt`: Đọc các đoạn ký tự liên tiếp và nối lại không mất dữ liệu thành mảng byte

### Hằng số và kiểu dữ liệu

- Hằng số giao thức: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` và các cờ phần đầu gói tin `FLAG_*`
- Các kiểu liệt kê: `QType`, `RCode`, `RData`, `Error`
- Các cấu trúc: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
