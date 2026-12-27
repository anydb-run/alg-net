# קידוד ופיענוח של פורמט שורת הודעות DNS

ספריית קידוד ופיענוח של הודעות DNS לסביבת `no_std`, התלויה ב-`alloc` ואינה תלויה ב-`serde` או בהבעות רגולריות. כסה את כותרת ההודעה, מקטעי השאלה, רשומות משאבים, דחיסת שמות דומיין, חלוקה של טקסט ארוך מדי לקטעים ומסגרות עם קידומת אורך TCP, ובשלב הפיענוח מגבילה בקפדנות את מספר הקפיצות ואת כיוונן של מצביעי הדחיסה.

## תכונות

- תמיכה מלאה ב-`A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` ובסוגים לא ידועים מסוג `Raw`
- קידוד שמות דומיין כולל טבלת דחיסה מובנית בעלת קיבולת ערימה קבועה, ללא צורך בטבלת האש בערימה; כמו כן, בהתאם ל-RFC 2782, דחיסה של שמות הדומיין ביעדי `SRV` מושבתת
- פיענוח שמות דומיין מחייב שמצביעי הדחיסה יצביעו בקפדנות קדימה; דוחה קפיצות לאחור, הפניות עצמיות, מעגלים, מספר קפיצות חריג, תוויות ארוכות מדי ושמות מלאים ארוכים מדי
- רשומות `TXT` ארוכות מדי נחלקות אוטומטית לקטעים בהתאם למגבלת האורך לכל תוו, ובשלב הפיענוח הן מחוברות ללא אובדן נתונים, תוך תמיכה ישירה ברשומות כגון מפתחות ציבוריים של RSA-2048
- `encode_with_limit` מבטלת אוטומטית את השינויים ברשומה הלא-שלמה כאשר נחצתה המגבלה, מגדירה את הדגל `TC` ומעדכנת את הספירה בכל הקטעים
- מספקת `reverse_owner_key` ליצירת מפתח קטן-אותיות בסדר הפוך וכן `normalize_name` לנרמול שמות, כדי להקל על אחסון מפתח-ערך מסודר ועל נסיגה לקידומת של תו גלובלי
- מספקת `hinfo_rfc8482` לבנייה עזרית וכן קידוד ופיענוח של מסגרות עם קידומת אורך TCP

## שימוש

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // נרמול שמות דומיין ויצירת מפתח בסדר הפוך
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // בניית כותרת הודעת תגובה
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // קידוד אוטומטי של TXT ארוך מדי לקטעים, כולל HINFO לפי RFC 8482 ו-EDNS0 OPT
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

  // קידוד, פיענוח ואריזה במסגרות TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // הגבלת אורך ההודעה והגדרה אוטומטית של TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## תיאור הממשק

### הודעות ומסגרות

- `Message::encode`: מקדדת הודעת DNS מלאה ומחזירה מערך בתים
- `Message::encode_with_limit`: מקדדת לפי מגבלת אורך בתים; כאשר נחצתה המגבלה, מבטלת את השינויים ברשומה הנוכחית, מגדירה את `TC` וחותכת את הרשומות הבאות
- `Message::decode`: בודקת את האורך, את בטיחות המצביעים, את גבולות הרשומות בכל קטע ואת הבתים הנלווים, ולאחר מכן מפענחת ל-`Message`
- `encode_tcp_frame`: מוסיפה קידומת אורך בת שני בתים בפורמט big-endian, ודוחה הודעות ריקות והודעות ארוכות מדי
- `decode_tcp_frame_len`: קוראת קידומת אורך בת שני בתים בפורמט big-endian, ודוחה קידומת שנחתכה ואורך אפס
- `hinfo_rfc8482`: בונה את נתוני העומס של רשומת `HINFO` עם `CPU` ששווה ל-`RFC8482` ו-`OS` ריק

### שמות דומיין וטקסט

- `normalize_name`: בודקת את אורך התוויות ואת אורך השם המלא, מסירה נקודה אחת בסוף השם והופכת אותו לאותיות ASCII קטנות; שם דומיין שורש מחזיר מחרוזת ריקה
- `reverse_owner_key`: מפיקה את הבתים של אותיות ASCII קטנות לפי סדר התוויות ההפוך, מופרדות ובסיומת ב-`\0`; שם דומיין שורש מחזיר מערך בתים ריק
- `encode_txt`: מחלקת פרוסת בתים באורך כלשהו לקטעי תווים בעלי קידומת אורך וכותבת אותם למופע; קלט ריק נכתב כבת אפס יחיד
- `decode_txt`: קוראת רצף של קטעי תווים ומחברת אותם ללא אובדן נתונים למערך בתים

### קבועים וסוגים

- קבועי פרוטוקול: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` ודגלי הכותרת `FLAG_*`
- סוגי enumeration: `QType`, `RCode`, `RData`, `Error`
- מבנים: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
