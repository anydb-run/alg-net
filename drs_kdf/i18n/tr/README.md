# drs_kdf

Karma derinlik sağlamlığı ve bit tersine çevirme grafik yapısının karışımına dayanan bellek-zorlayıcı parola karma kütüphanesi; iki boyutlu BlaMka tur fonksiyonu ve sabit uzunluklu tuzlu ikili çıktı kullanır, ayrıca [fearless_simd](https://crates.io/crates/fearless_simd) aracılığıyla platformlar arası güvenli vektör hızlandırması sağlar.

## Özellikler

- Tek iş parçacıklı deterministik bellek grafiği: İlk turda, çok kiracılı paylaşımlı önbellek zamanlama yan kanallarını önlemek için yalnızca veriye bağlı olmayan derinlik sağlamlığı ve bit tersine çevirme grafik kenarları kullanılır.
- Özel donanıma karşı dengeleme: Varsayılan karma mod, sonraki turlarda veriye bağlı bellek erişimi ekler; isteğe bağlı olarak tüm turlar boyunca yalnızca veriye bağlı olmayan mod seçilebilir.
- Sabit uzunluklu ikili kodlama: Çıktı sabit olarak 49 bayttır; sırasıyla sürüm numarası, rastgele tuz ve doğrulama özeti.
- Yeniden kullanım ve otomatik sıfırlama: Genişletilebilir çalışma alanı arabelleği sunar; kapsam dışına çıkıldığında veya açıkça çağrıldığında kelimeler sıfırlanarak silinir.
- Sabit süreli doğrulama: Bilinmeyen sürüm numaraları doğrudan reddedilir; özet karşılaştırması bayt bayt XOR biriktirme yöntemiyle yapılır.

## Çıktı düzeni

- Ofset 0: Sürüm baytı; derleme zamanındaki blok sayısını ve tur modunu eşler.
- Ofset 1 ila 17: Rastgele tuz; işletim sisteminin güvenli rastgelelik kaynağı tarafından oluşturulur.
- Ofset 17 ila 49: Türetilmiş doğrulama özeti; [blake2](https://crates.io/crates/blake2) kütüphanesinin değişken uzunluklu karma özelliğinden elde edilir.

## Parametre modları

- `VER_V1`: Varsayılan karma mod; 4 MiB bellek, üç tur yineleme.
- `VER_V2`: Yüksek hassasiyetli karma mod; 16 MiB bellek, üç tur yineleme.
- `VER_V1_IMHF`: Tüm turlar boyunca yalnızca veriye bağlı olmayan mod; 4 MiB bellek, üç tur yineleme.

## Kullanım örneği

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Varsayılan mod ve sistem rastgele tuzu kullanarak karma hesapla
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Tüm turlar boyunca yalnızca veriye bağlı olmayan modu kullan
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Yeniden kullanılabilen ve otomatik sıfırlanan çalışma alanı arabelleğiyle karma ve doğrulama gerçekleştir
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

## Arayüz açıklaması

- `hash`: Varsayılan modu ve rastgele tuzu kullanarak sabit uzunlukta parola karma değeri oluşturur.
- `hash_with_ver`: Belirtilen sürüm modunu kullanır ve rastgele tuz oluşturur.
- `hash_with_ver_salt`: Belirtilen sürüm modu ve harici tuz değerini kullanarak deterministik sonuç üretir.
- `hash_with_scratch`: Çağıran tarafın sahip olduğu çalışma alanı arabelleğini yeniden kullanarak karma hesaplar.
- `verify`: Parola ile kodlanmış karma değerini sabit süreli olarak doğrular; bilinmeyen sürümler için false döndürür.
- `verify_with_scratch`: Çalışma alanı arabelleğini yeniden kullanarak sabit süreli doğrulama yapar; mod uyuşmazlığında false döndürür.
- `needs_rehash`: Kodlanmış sürüm ile hedef mod farklıysa veya sürüm bilinmiyorsa true döndürür.
- `Scratch`: Yeniden kullanımı, açık sıfırlamayı ve ayrıştırma sırasında otomatik sıfırlamayı destekleyen genel bellek matrisi.
