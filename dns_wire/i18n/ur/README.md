# DNS پیغام کی لائن فارمیٹ کی انکوڈنگ اور ڈیکوڈنگ

`no_std` ماحول کے لیے DNS پیغامات کی انکوڈنگ اور ڈیکوڈنگ لائبریری، جو `alloc` پر منحصر ہے مگر `serde` اور ریگولر ایکسپریشنز پر نہیں۔ یہ میسج ہیڈر، سوالیہ حصہ، ریسورس ریکارڈز، ڈومین نام کمپریشن، طویل متن کی حصوں میں تقسیم اور TCP طوالت پریفکس فریمز کو کور کرتا ہے، نیز ڈیکوڈنگ کے مرحلے میں کمپریشن پوائنٹرز کی چھلانگوں کی تعداد اور سمت پر سخت حدود عائد کرتا ہے۔

## خصوصیات

- مکمل طور پر `A`، `AAAA`، `NS`، `CNAME`، `PTR`، `MX`، `TXT`، `SOA`، `SRV`، `TLSA`، `CAA`، `HINFO`، `OPT` اور نامعلوم قسم `Raw` کی حمایت
- ڈومین نام کی انکوڈنگ میں مقررہ گنجائش والا اسٹیک پر مبنی کمپریشن ٹیبل شامل ہے، جس کی وجہ سے ہیپ پر ہیش ٹیبل کی ضرورت نہیں؛ نیز RFC 2782 کے مطابق `SRV` کے ہدفی ڈومین نامز پر کمپریشن غیر فعال ہے
- ڈومین نام کی ڈیکوڈنگ میں کمپریشن پوائنٹرز کو لازماً صرف آگے کی جانب اشارہ کرنا پڑتا ہے؛ آگے کی چھلانگ، خود حوالہ، حلقہ، حد سے زیادہ چھلانگیں، طویل لیبلز اور طویل مکمل نام مسترد کیے جاتے ہیں
- طویل `TXT` کو حرفی حصوں کی زیادہ سے زیادہ حد کے مطابق خودکار طور پر تقسیم کرکے انکوڈ کیا جاتا ہے، جبکہ ڈیکوڈنگ کے دوران بغیر کسی نقصان کے دوبارہ جوڑا جاتا ہے؛ یہ براہِ راست RSA-2048 پبلک کی ریکارڈز کو سپورٹ کرتا ہے
- `encode_with_limit` حد سے تجاوز پر غیر مکمل ریکارڈ کو خودکار طور پر واپس لیتا ہے، `TC` فلیگ سیٹ کرتا ہے اور ہر حصے کی گنتی اپ ڈیٹ کرتا ہے
- `reverse_owner_key` الٹی ترتیب چھوٹے حروف کی اور `normalize_name` نارملائزیشن فنکشن فراہم کرتا ہے، جو ترتیب شدہ کی-ویلیو اسٹوریج اور وائلڈ کارڈ پریفکس بیک آف کو آسان بناتے ہیں
- `hinfo_rfc8482` معاون کنسٹرکشن اور TCP طوالت پریفکس فریمز کی انکوڈنگ اور ڈیکوڈنگ فراہم کرتا ہے

## استعمال

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // ڈومین نام نارملائزیشن اور الٹی ترتیب کی کی جنریشن
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // جوابی میسج ہیڈر کی تعمیر
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // طویل TXT کی خودکار حصوں میں تقسیم انکوڈنگ، ساتھ RFC 8482 HINFO اور EDNS0 OPT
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

  // انکوڈنگ، ڈیکوڈنگ اور TCP فریمز میں پیچیدہ کرنا
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // پیغام کی طوالت محدود کرنا اور خودکار طور پر TC سیٹ کرنا
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## انٹرفیس کی وضاحت

### پیغامات اور فریمز

- `Message::encode`: مکمل DNS پیغام کو انکوڈ کرتا ہے اور بائٹس کا ارای واپس کرتا ہے
- `Message::encode_with_limit`: بائٹس کی مقررہ حد کے مطابق انکوڈ کرتا ہے؛ حد سے تجاوز پر موجودہ ریکارڈ کو واپس لیتا ہے، `TC` سیٹ کرتا ہے اور بعد کے ریکارڈز کو کاٹ دیتا ہے
- `Message::decode`: طوالت، پوائنٹر کی حفاظت، ہر حصے کے ریکارڈ کی حدود اور اضافی بائٹس کی جانچ کے بعد پیغام کو `Message` میں ڈیکوڈ کرتا ہے
- `encode_tcp_frame`: دو بائٹس کا بگ اینڈین طوالت پریفکس شامل کرتا ہے؛ خالی پیغامات اور طویل پیغامات مسترد کرتا ہے
- `decode_tcp_frame_len`: دو بائٹس کا بگ اینڈین طوالت پریفکس پڑھتا ہے؛ ادھورا پریفکس اور صفر طوالت مسترد کرتا ہے
- `hinfo_rfc8482`: ایسا `HINFO` ریکارڈ پیلوڈ تیار کرتا ہے جس کا `CPU` حصہ `RFC8482` اور `OS` حصہ خالی ہو

### ڈومین نام اور متن

- `normalize_name`: لیبلز اور مکمل نام کی طوالت کی جانچ کرتا ہے، آخر میں موجود ایک نقطہ ہٹاتا ہے اور نام کو ASCII چھوٹے حروف میں تبدیل کرتا ہے؛ روٹ ڈومین نام کے لیے خالی اسٹرنگ واپس کرتا ہے
- `reverse_owner_key`: لیبلز کو الٹی ترتیب میں ASCII چھوٹے حروف کے بائٹس کے طور پر پیش کرتا ہے، جنہیں `\0` سے الگ اور اختتام تک لگاتا ہے؛ روٹ ڈومین نام کے لیے خالی بائٹس کا ارای واپس کرتا ہے
- `encode_txt`: کسی بھی طوالت کے بائٹس سلیس کو طوالت پریفکس والے متعدد حرفی حصوں میں تقسیم کرکے بفر میں لکھتا ہے؛ خالی ان پٹ کے لیے ایک صفر بائٹ لکھتا ہے
- `decode_txt`: مسلسل حرفی حصوں کو پڑھ کر بغیر کسی نقصان کے دوبارہ جوڑ کر بائٹس کا ارای تیار کرتا ہے

### مستقلات اور اقسام

- پروٹوکول مستقلات: `HEADER_LEN`، `EDNS_UDP_MAX`، `MAX_LABEL_LEN`، `MAX_NAME_LEN`، `MAX_PTR_JUMP`، `CLASS_IN` اور میسج ہیڈر کے فلیگز `FLAG_*`
- اینوم اقسام: `QType`، `RCode`، `RData`، `Error`
- سٹرکچرز: `Header`، `Question`، `ResourceRecord`، `EdnsOpt`، `Message`
