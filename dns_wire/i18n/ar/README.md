# ترميز وفك ترميز تنسيق الحقل البرقي لرسائل DNS

مكتبة ترميز وفك ترميز رسائل DNS لبيئة `no_std`، تعتمد على `alloc` ولا تعتمد على `serde` أو التعبيرات النمطية. تغطي ترويسة الرسالة وقسم الأسئلة وسجلات الموارد وضغط أسماء النطاقات وتقسيم النصوص الطويلة جدًا وإطارات البادئة بطول TCP، مع فرض قيود صارمة على عدد قفزات مؤشرات الضغط واتجاهها أثناء مرحلة فك الترميز.

## الميزات

- دعم كامل لأنواع `A` و`AAAA` و`NS` و`CNAME` و`PTR` و`MX` و`TXT` و`SOA` و`SRV` و`TLSA` و`CAA` و`HINFO` و`OPT` والنوع المجهول `Raw`
- ترميز أسماء النطاقات يتضمن جدول ضغط مدمجًا بسعة مكدس ثابتة دون الحاجة إلى جدول تجزئة على الكومة، مع تعطيل ضغط أسماء النطاقات المستهدفة في `SRV` وفقًا لـ RFC 2782
- فك ترميز أسماء النطاقات يفرض أن تشير مؤشرات الضغط بشكل صارم إلى مواقع سابقة، مع رفض القفزات الأمامية والإشارات الذاتية والحلقات وتجاوز الحد الأقصى لعدد القفزات والعلامات الطويلة جدًا والأسماء الكاملة الطويلة جدًا
- تقسيم ورميز قيم `TXT` الطويلة تلقائيًا إلى أجزاء بحسب الحد الأقصى لحجم الحرف، مع إعادة دمجها دون فقدان للبيانات عند فك الترميز، ودعم مباشر لسجلات المفاتيح العامة RSA-2048
- عند تجاوز الحد الأقصى، تقوم `encode_with_limit` بالتراجع تلقائيًا عن السجلات غير المكتملة وتفعيل علامة `TC` وتحديث أعداد كل قسم
- توفر دالة `reverse_owner_key` مفتاحًا مقلوبًا بأحرف صغيرة ودالة `normalize_name` للتوحيد، مما يسهل تخزين أزواج مفتاح-قيمة بترتيب ودعم التراجع عن بادئات البدل
- توفر `hinfo_rfc8482` للمساعدة في الإنشاء، بالإضافة إلى ترميز وفك ترميز إطارات البادئة بطول TCP

## الاستخدام

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // توحيد اسم النطاق وإنشاء المفتاح المقلوب
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // إنشاء ترويسة رسالة الاستجابة
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // ترميز TXT الطويل تلقائيًا مع تقسيمه، مع تضمين HINFO وفقًا لـ RFC 8482 وEDNS0 OPT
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

  // الترميز وفك الترميز وتغليف إطار TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // تحديد طول الرسالة وتفعيل علامة TC تلقائيًا
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## وصف الواجهات

### الرسائل والإطارات

- `Message::encode`: ترميز رسالة DNS كاملة وإرجاع مصفوفة بايتات
- `Message::encode_with_limit`: الترميز وفقًا للحد الأقصى بالبايتات، والتراجع عن السجل الحالي وتفعيل علامة `TC` وقطع السجلات اللاحقة عند التجاوز
- `Message::decode`: التحقق من الطول وأمان المؤشرات وحدود السجلات في كل قسم والبايتات الزائدة، ثم فك الترميز إلى `Message`
- `encode_tcp_frame`: إضافة بادئة طول مكونة من بايتين بنظام big-endian، ورفض الرسائل الفارغة أو الطويلة جدًا
- `decode_tcp_frame_len`: قراءة بادئة الطول المكونة من بايتين بنظام big-endian، ورفض البادئات المقطوعة أو الطول الصفري
- `hinfo_rfc8482`: إنشاء حمولة سجل `HINFO` حيث تكون `CPU` هي `RFC8482` و`OS` فارغة

### أسماء النطاقات والنصوص

- `normalize_name`: التحقق من طول العلامات والاسم الكامل، وإزالة النقطة النهائية الواحدة وتحويله إلى أحرف صغيرة بنظام ASCII، وإرجاع سلسلة فارغة للاسم الجذري
- `reverse_owner_key`: إرجاع بايتات الأحرف الصغيرة بنظام ASCII بترتيب عكسي للعلامات، مفصولة ومنتهية بـ `\0`، وإرجاع مصفوفة بايتات فارغة للاسم الجذري
- `encode_txt`: تقسيم أي مقطع بايتات إلى أجزاء أحرف متعددة ببادئات طول وكتابتها في المخزن المؤقت، وكتابة بايت صفري واحد للإدخال الفارغ
- `decode_txt`: قراءة أجزاء الأحرف المتتالية وإعادة دمجها دون فقدان للبيانات في مصفوفة بايتات

### الثوابت والأنواع

- ثوابت البروتوكول: `HEADER_LEN` و`EDNS_UDP_MAX` و`MAX_LABEL_LEN` و`MAX_NAME_LEN` و`MAX_PTR_JUMP` و`CLASS_IN` وعلامات ترويسة الرسالة `FLAG_*`
- أنواع التعداد: `QType` و`RCode` و`RData` و`Error`
- الهياكل: `Header` و`Question` و`ResourceRecord` و`EdnsOpt` و`Message`
