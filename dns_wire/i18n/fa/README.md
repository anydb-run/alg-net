# رمزگذاری و رمزگشایی قالب خطی پیام‌های DNS

کتابخانهٔ رمزگذاری و رمزگشایی پیام‌های DNS برای محیط `no_std` که به `alloc` وابسته است و به `serde` و عبارت‌های منظم نیازی ندارد. سربرگ، بخش پرسش، رکوردهای منابع، فشرده‌سازی نام دامنه، تقسیم متن‌های بسیار طولانی و فریم‌های پیش‌افزوده با طول TCP را پوشش می‌دهد و در مرحلهٔ رمزگشایی، تعداد و جهت پرش‌های اشاره‌گر فشرده‌سازی را به‌شدت محدود می‌سازد.

## ویژگی‌ها

- پشتیبانی کامل از `A`، `AAAA`، `NS`، `CNAME`، `PTR`، `MX`، `TXT`، `SOA`، `SRV`، `TLSA`، `CAA`، `HINFO`، `OPT` و نوع ناشناختهٔ `Raw`
- کدگذاری دامنه‌ها جدول فشرده‌سازی با ظرفیت پشتهٔ ثابت را درون‌سازی دارد و نیازی به جدول هش روی پشته نیست؛ همچنین طبق RFC 2782 فشرده‌سازی دامنه‌های هدف `SRV` را غیرفعال می‌کند
- رمزگشایی دامنه‌ها الزام می‌کند اشاره‌گرهای فشرده‌سازی صرفاً به‌سمت جلو اشاره کنند؛ پرش‌های معکوس، ارجاع به خود، حلقه‌ها، تعداد پرش‌های بیش‌ازحد، برچسب‌های بسیار طولانی و نام‌های کامل بسیار طولانی را رد می‌کند
- `TXT`های بسیار طولانی به‌طور خودکار بر اساس حداکثر طول بخش‌های کاراکتری تقسیم و کدگذاری می‌شوند و هنگام رمزگشایی بدون از دست رفتن داده دوباره به هم متصل می‌شوند؛ مستقیماً از رکوردهای کلید عمومی RSA-2048 پشتیبانی می‌کنند
- `encode_with_limit` هنگام تجاوز از حد، رکوردهای ناتمام را به‌طور خودکار بازگردانده، نشانگر `TC` را تنظیم و شمارش هر بخش را به‌روزرسانی می‌کند
- توابع `reverse_owner_key` برای تولید کلید کوچک‌نویس معکوس و `normalize_name` برای استانداردسازی نام ارائه می‌دهد تا ذخیره‌سازی مرتب کلید-مقدار و بازگشت به پیشوند نمادگذاری‌شده آسان‌تر شود
- ساخت کمکی `hinfo_rfc8482` و رمزگذاری/رمزگشایی فریم‌های پیش‌افزوده با طول TCP را ارائه می‌دهد

## استفاده

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // استانداردسازی نام دامنه و تولید کلید معکوس
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // ساخت سربرگ پیام پاسخ
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // کدگذاری خودکار TXTهای بسیار طولانی با تقسیم‌بندی، همراه با HINFO طبق RFC 8482 و EDNS0 OPT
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

  // رمزگذاری، رمزگشایی و بسته‌بندی در فریم TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // محدودسازی طول پیام و تنظیم خودکار نشانگر TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## توضیحات رابط

### پیام‌ها و فریم‌ها

- `Message::encode`: یک پیام DNS کامل را کدگذاری کرده و آرایهٔ بایت‌ها را برمی‌گرداند
- `Message::encode_with_limit`: با حداکثر طول بایتی کدگذاری می‌کند؛ در صورت تجاوز، رکورد جاری را بازگردانده، نشانگر `TC` را تنظیم و رکوردهای بعدی را قطع می‌سازد
- `Message::decode`: پس از بررسی طول، ایمنی اشاره‌گرها، مرزهای رکوردهای هر بخش و بایت‌های اضافی انتهایی، آن را به `Message` رمزگشایی می‌کند
- `encode_tcp_frame`: پیش‌افزودهٔ طول دو‌بایتی با ترتیب بایت بزرگ اضافه می‌کند و پیام‌های خالی یا بسیار طولانی را رد می‌سازد
- `decode_tcp_frame_len`: پیش‌افزودهٔ طول دو‌بایتی با ترتیب بایت بزرگ را می‌خواند و پیش‌افزوده‌های ناقص یا طول صفر را رد می‌سازد
- `hinfo_rfc8482`: بار مفید رکورد `HINFO` را با مقدار `CPU` برابر `RFC8482` و `OS` خالی می‌سازد

### دامنه‌ها و متن‌ها

- `normalize_name`: طول برچسب‌ها و نام کامل را بررسی می‌کند، یک نقطهٔ انتهایی منفرد را حذف و آن را به ASCII کوچک‌نویس تبدیل می‌کند؛ برای دامنهٔ ریشه رشتهٔ خالی برمی‌گرداند
- `reverse_owner_key`: بایت‌های ASCII کوچک‌نویس‌شده را به ترتیب معکوس برچسب‌ها خروجی می‌دهد و آن‌ها را با `\0` جدا و خاتمه می‌دهد؛ برای دامنهٔ ریشه آرایهٔ بایت خالی برمی‌گرداند
- `encode_txt`: یک برش بایتی با هر طولی را به چندین بخش کاراکتری با پیش‌افزودهٔ طول تقسیم و در بافر می‌نویسد؛ ورودی خالی را به یک بایت صفر تبدیل می‌کند
- `decode_txt`: بخش‌های کاراکتری متوالی را می‌خواند و آن‌ها را بدون از دست رفتن داده به یک آرایهٔ بایتی متصل می‌سازد

### ثابت‌ها و نوع‌ها

- ثابت‌های پروتکل: `HEADER_LEN`، `EDNS_UDP_MAX`، `MAX_LABEL_LEN`، `MAX_NAME_LEN`، `MAX_PTR_JUMP`، `CLASS_IN` و نشانگرهای سربرگ `FLAG_*`
- نوع‌های enumerative: `QType`، `RCode`، `RData`، `Error`
- ساختارها: `Header`، `Question`، `ResourceRecord`، `EdnsOpt`، `Message`
