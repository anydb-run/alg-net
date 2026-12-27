# drs_kdf

Qarışıq dərinlik möhkəmliyi və bit tərsinə çevirmə qraf strukturlarına əsaslanan yaddaş-intensiv parol həşləmə kitabxanası; ikiölçülü BlaMka dövr funksiyasından və sabit uzunluqlu duzlu ikili çıxışdan istifadə edir, [fearless_simd](https://crates.io/crates/fearless_simd) vasitəsilə platformalararası təhlükəsiz vektor sürətləndirməsi təmin edir.

## Xüsusiyyətlər

- Tək xəttli determinativ yaddaş qrafı: ilk dövrdə yalnız verilənlərdən asılı olmayan dərinlik möhkəmliyi və bit tərsinə çevirmə qraf kənarlarından istifadə edilərək çoxabunəli paylaşılan keş zamanlama yan kanalları aradan qaldırılır.
- Xüsusi aparat təminatına qarşı tarazlıq: standart qarışıq rejim sonrakı dövrlərdə verilənlərdən asılı yaddaş çıxışları əlavə edir; bütün dövrlər üçün yalnız verilənlərdən asılı olmayan rejim də seçilə bilər.
- Sabit uzunluqlu ikili kodlaşdırma: çıxış həmişə 49 baytdır və ardıcıllıqla versiya nömrəsini, təsadüfi duzu və yoxlama xülasəsini ehtiva edir.
- Təkrar istifadə və avtomatik sıfırlama: universal iş sahəsi buferi təqdim olunur; skopdan çıxarkən və ya açıq çağırış zamanı hər söz ayrı-ayrılıqda silinir.
- Sabit zamanlı yoxlama: naməlum versiya nömrəsi dərhal rədd edilir; xülasələrin müqayisəsi bayt-bayt XOR yığılması ilə həyata keçirilir.

## Çıxış strukturu

- Ofset 0: versiya baytı, kompilyasiya zamanı blok sayını və dövr rejimini əks etdirir.
- Ofset 1–17: təsadüfi duz, əməliyyat sisteminin təhlükəsiz təsadüfi mənbəyi tərəfindən yaradılır.
- Ofset 17–49: törəmə yoxlama xülasəsi, [blake2](https://crates.io/crates/blake2) kitabxanasının dəyişən çıxışlı həş funksiyası əsasında çıxarılır.

## Parametr rejimləri

- `VER_V1`: standart qarışıq rejim, 4 MiB yaddaş, üç dövr.
- `VER_V2`: yüksək həssaslıqlı qarışıq rejim, 16 MiB yaddaş, üç dövr.
- `VER_V1_IMHF`: bütün dövrlər üçün yalnız verilənlərdən asılı olmayan rejim, 4 MiB yaddaş, üç dövr.

## İstifadə nümunəsi

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Standart rejim və sistem təsadüfi duzu ilə həş hesablamaq
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Bütün dövrlər üçün yalnız verilənlərdən asılı olmayan rejimdən istifadə etmək
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Təkrar istifadə olunan və avtomatik sıfırlanan iş sahəsi buferi ilə həş və yoxlama aparmaq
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

## Arayüz izahı

- `hash`: standart rejim və təsadüfi duzdan istifadə edərək sabit uzunluqlu parol həşi yaradır.
- `hash_with_ver`: versiya rejimini müəyyən edir və təsadüfi duz yaradır.
- `hash_with_ver_salt`: versiya rejimini və xarici duz dəyərini müəyyən edir, determinativ nəticə çıxarır.
- `hash_with_scratch`: çağırışçının saxladığı iş sahəsi buferindən istifadə edərək həş hesablamaq.
- `verify`: parol ilə kodlanmış həşi sabit zamanlı şəkildə yoxlayır; naməlum versiya halında `false` qaytarır.
- `verify_with_scratch`: iş sahəsi buferindən istifadə edərək sabit zamanlı yoxlama aparmaq; rejim uyğun gəlmədikdə `false` qaytarır.
- `needs_rehash`: kodlanmış versiya hədəf rejimlə uyğun gəlmədikdə və ya naməlum versiya olduqda `true` qaytarır.
- `Scratch`: təkrar istifadəni və açıq sıfırlamanı dəstəkləyən, destruktorda isə avtomatik sıfırlanan universal yaddaş matrisi.
