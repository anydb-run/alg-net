# מאגר קידומות IPv6 /64 וקידוד/פענוח דומיינים הפוכים ללא מצב

`v6pool` מספקת סוג ערך לקידומת IPv6 `/64`, התחשבות בזהויות ממשק שמורות עם נגזרות נחרטות, קידוד ופענוח דו-כיווני ללא הקצאה של `ip6.arpa.`, וכן קידוד ופענוח ללא מצב של שמות מארח ל-DNS הפוך עם אישור קדמי.

גם כאשר `std` מושבת כברירת מחדל, ניתן להשתמש בחבילה בסביבת `no_std` עם `alloc`. קידוד ופענוח הליבה אינם תלויים בביטויים רגולריים או במסגרות סידוק, וכל השחלות משתמשות ב-[ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## שימוש

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // בניית קידומת /64 מהכתובת ואפסון סיבי המארח.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("כתובת IPv6 חוקית"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("רשת חוקית")
  );

  // נגזרת נחרטת של זהות ממשק שאינה שמורה.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // קידוד ופענוח דו-כיווני של ip6.arpa. בחציצה בערימה.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // מעבר דו-כיווני ללא מצב בין שמות מארחים קדמיים להפוכים.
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

## תיאור הממשק

### Prefix64

שומרת בתים של קידומת רשת בסדר ביג-אנדיאן; תומכת בבנייה, בבדיקת השתייכות ובמיזוג כתובות.

- `from_octets`: בניית קידומת `/64` ממערך בתים בסדר ביג-אנדיאן.
- `from_ipv6`: חיתוך 64 הביטים העליונים של הכתובת ומסנן סיבי המארח.
- `octets`: מחזירה מערך בתים של הקידומת.
- `network`: מחזירה את כתובת הבסיס של הרשת עם סיבי המארח מאופסים.
- `contains`: בודקת אם הכתובת משתייכת לקידומת `/64` הנוכחית.
- `compose`: מאחדת את הקידומת וזהות הממשק ליצירת כתובת IPv6 מלאה.

### התחשבות בזהויות שמורות ונגזרות

- `is_reserved_iid`: מסמנת את כתובת האנycast של נתב התת-רשת `0`, את שערת ברירת המחדל `1`, את המקרה שבו כל הביטים הנמוכים אפסים, את הטווחים השמורים לפי RFC 5453, את טווח האנycast של התת-רשת לפי RFC 2526 ואת הטווח השמור לפי IANA עבור EUI-64 באתרנט.
- `derive_iid`: משלבת מספר דומיין ואלגברה כדי לגזור באופן נחרט, באמצעות `ihash::hash64`, זהות ממשק שאינה שמורה.
- `iid_from_seed`: ממפה באופן נחרט זרע כלשהו לזהות ממשק שאינה שמורה.

### דומיין הפוך של ip6.arpa.

- `IP6_ARPA_MAX_LEN`: אורך הבתים הקבוע של דומיין הפוך תקני בריש נמוך `ip6.arpa.`.
- `encode_ip6_arpa`: כותבת חצי-בתים הפוכים בריש נמוך ואת הסיומת `.ip6.arpa.` לחציצה בערימה שמספק הקורא, ללא הקצאה בגב.
- `decode_ip6_arpa`: מנתחת דומיין `ip6.arpa` באופן שאינו תלוי בריש, מאפשרת נקודה סופית אחת או היעדרה, ומדחה תווים בלתי חוקיים, מספר לא תקני של חצי-בתים וסיומת שגויה.

### קידוד ופענוח שמות מארח ללא מצב

משתמשת בתבנית `v6-<16位小写hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: בודקת את התווים התקינים לדומיין, את אי-הריקות ואת מגבלות האורך של התוויות ושל שם הדומיין השורש, ומנרמלת אותן לריש נמוך לפני פלט שם המארח.
- `decode_fcrdns`: מנתחת שם מארח באופן שאינו תלוי בריש ומאפשרת נקודה סופית אחת, בודקת את שם הדומיין השורש ואת התוויות ומחזירה תווית מארח בריש נמוך וזהות ממשק.
