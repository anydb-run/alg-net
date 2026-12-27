# drs_kdf

Aralash chuqurlikka mustahkamlik va bitlarni teskari oʻzgartirish grafi tuzilishiga asoslangan xotira jihatidan murakkab parol xesh kutubxonasi; u ikki oʻlchamli BlaMka aylanma funksiyasi va doimiy uzunlikdagi tuz qoʻshilgan ikkilik chiqishdan foydalanadi hamda [fearless_simd](https://crates.io/crates/fearless_simd) orqali platformalararo xavfsiz vektorli tezlashtirishni taʼminlaydi.

## Xususiyatlar

- Bir oʻzakli deterministik xotira grafi: dastlabki aylanmada faqat maʼlumotdan mustaqil chuqurlikka mustahkamlik va bitlarni teskari oʻzgartirish grafi qirralaridan foydalanib, koʻp ijarachili umumiy keshdagi vaqt tomonli kanallarni bartaraf etadi.
- Maxsus apparatga qarshi muvozanat: standart aralash sozlamada keyingi aylanmalarda maʼlumotga bogʻliq xotira kirishlari joriy etiladi; barcha aylanmalarda faqat maʼlumotdan mustaqil sozlamani tanlash ham mumkin.
- Doimiy uzunlikdagi ikkilik kodlash: chiqish hajmi 49 bayt boʻlib, ketma-ket ravishda versiya raqami, tasodifiy tuz va tekshiruv xulosasini oʻz ichiga oladi.
- Qayta foydalanish va avtomatik nolga tenglash: universal ish maydoni buferi taqdim etiladi; doiradan chiqilganda yoki aniq buyruq berilganda barcha soʻzlar yoʻqoluvchan tarzda nolga tenglashtiriladi.
- Doimiy vaqtda tekshirish: nomaʼlum versiya raqami darhol rad etiladi, xulosa esa baytmabayt XOR yigʻilishi orqali taqqoslanadi.

## Chiqish tuzilishi

- 0 ofset: versiya bayti; kompilyatsiya paytidagi bloklar soni va aylanma sozlamasini belgilaydi.
- 1–17 ofsetlar: tasodifiy tuz; operatsion tizim xavfsiz tasodifiylik manbasi orqali hosil qilinadi.
- 17–49 ofsetlar: hosil qilingan tekshiruv xulosasi; [blake2](https://crates.io/crates/blake2) ning oʻzgaruvchan chiqishli xesh funksiyasidan olinadi.

## Parametr sozlamalari

- `VER_V1`: standart aralash sozlama, 4 MiB xotira, uch aylanma.
- `VER_V2`: yuqori sezuvchanlikdagi aralash sozlama, 16 MiB xotira, uch aylanma.
- `VER_V1_IMHF`: barcha aylanmalarda faqat maʼlumotdan mustaqil sozlama, 4 MiB xotira, uch aylanma.

## Foydalanish namoyishi

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Standart sozlama va tizim tasodifiy tuzidan foydalanib xeshni hisoblash
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Barcha aylanmalarda faqat maʼlumotdan mustaqil sozlamadan foydalanish
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Qayta foydalaniladigan va avtomatik nolga tenglashuvchi ish maydoni buferi yordamida xeshni hisoblash hamda tekshirish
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

## Interfeys tushuntirishlari

- `hash`: standart sozlama va tasodifiy tuzdan foydalanib doimiy uzunlikdagi parol xeshini hosil qiladi.
- `hash_with_ver`: versiya sozlamasini belgilab tasodifiy tuz hosil qiladi.
- `hash_with_ver_salt`: versiya sozlamasi va tashqi tuz qiymatini belgilab deterministik natija beradi.
- `hash_with_scratch`: chaqiruvchi egasidagi ish maydoni buferidan foydalanib xeshni hisoblaydi.
- `verify`: parolni va uning kodlangan xeshini doimiy vaqtda tekshiradi; nomaʼlum versiya uchun yolgʻon qaytaradi.
- `verify_with_scratch`: ish maydoni buferidan foydalanib doimiy vaqtda tekshirishni bajaradi; sozlamalar mos kelmasa yolgʻon qaytaradi.
- `needs_rehash`: kodlangan versiya maqsadli sozlamaga mos kelmasa yoki nomaʼlum boʻlsa haqiqiy qiymat qaytaradi.
- `Scratch`: qayta foydalanish, aniq nolga tenglash va destruktor paytida avtomatik nolga tenglashni qoʻllab-quvvatlaydigan universal xotira matritsasi.
