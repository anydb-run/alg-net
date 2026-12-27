# mime_stream

Bộ phân tích RFC 5322 và MIME luồng một lượt, trình xây dựng thông điệp và máy trạng thái SMTP trong suốt dấu chấm.

Hướng đến chuỗi nhận, lập chỉ mục và chuyển phát email, giải mã từ mã hóa không dùng biểu thức chính quy, phân tích luồng trên mọi ranh giới byte, định vị offset gốc của tệp đính kèm, bảo vệ chống chèn tiêu đề và loại bỏ trùng lặp bằng nhân đôi dấu chấm.

## Tính năng

- Máy trạng thái hữu hạn luồng một lượt, hỗ trợ nạp dữ liệu theo từng khối byte tùy ý, kết quả đầu ra nhất quán với phân tích toàn bộ gói tin
- Trích xuất các trường envelope, đếm vòng lặp và tóm tắt văn bản thuần túy, tóm tắt được cắt ngắn an toàn theo ranh giới ký tự UTF-8
- Ghi lại chính xác khoảng bắt đầu và kết thúc của các tệp đính kèm `multipart` đa cấp trong luồng byte gốc, không lưu trữ tạm nội dung tệp đính kèm
- Ngăn chặn nghiêm ngặt tiêu đề đơn quá dài, tổng byte tiêu đề vượt giới hạn và lồng ghép quá sâu
- Giải mã từ mã hóa RFC 2047 không dùng biểu thức chính quy, hỗ trợ Base64, Quoted-Printable và gộp khoảng trắng giữa các từ liền kề
- Trình xây dựng thông điệp RFC 5322 chuẩn hóa, ngăn chặn chèn CRLF vào tên và giá trị tiêu đề
- Máy trạng thái nhân đôi và loại bỏ dấu chấm SMTP RFC 5321 không cấp phát bộ nhớ, trả về chính xác số byte đã tiêu thụ

## Minh họa sử dụng

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // Xây dựng thông điệp RFC 5322 chuẩn
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // Nạp dần vào bộ phân tích theo từng khối nhỏ
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // Giải mã độc lập các từ mã hóa RFC 2047
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // Nhân đôi và loại bỏ dấu chấm SMTP hai chiều
  let mut stuffed = Vec::new();
  let mut stuffer = DotStuffer::new();
  stuffer.push(&raw, &mut stuffed);
  stuffer.finish(&mut stuffed);

  let mut restored = Vec::new();
  let mut unstuffer = DotUnstuffer::new();
  let step = unstuffer.push(&stuffed, &mut restored)?;
  assert_eq!(
    step,
    DotStep::Done {
      consumed: stuffed.len()
    }
  );
  assert_eq!(restored, raw);
  println!("dot_roundtrip_len={}", restored.len());
  Ok(())
}
```

## Mô tả giao diện

- `ParserCfg`: Cấu hình giới hạn phân tích luồng, bao gồm `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` và `max_snippet_byte`
- `MimeParser`: Máy trạng thái phân tích luồng, cung cấp `new`, `feed`, `finish`
- `ParsedMail`: Kết quả phân tích, bao gồm `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` và `attachment_li`
- `AttachmentMeta`: Siêu dữ liệu tệp đính kèm, bao gồm `part_idx`, `file_name`, `content_type`, `disposition`, `offset` và `len`
- `decode_rfc2047`: Giải mã từ mã hóa RFC 2047 không dùng biểu thức chính quy, hỗ trợ chuyển đổi an toàn sang UTF-8, ASCII và ISO-8859-1
- `MailBuilder`: Trình xây dựng thông điệp RFC 5322, hỗ trợ `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` và `finish`
- `DotStuffer`: Máy trạng thái nhân đôi dấu chấm SMTP, cung cấp `new`, `push`, `finish`
- `DotUnstuffer`: Máy trạng thái loại bỏ dấu chấm SMTP, cung cấp `new`, `push`, trả về `DotStep` để chỉ báo kết thúc và số byte đã tiêu thụ
- `Error`: Kiểu liệt kê lỗi, bao gồm `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` và `InvalidDotStream`
