# Ikki stekli manzillarning tarmoq segmentlariga mosligi

`CidrNet` IPv6 ga akslantirilgan IPv4 manzillari bilan mahalliy IPv4 manzillarni bir xil manzillar oilasida taqqoslaydi. Tuzilish paytida mezbon bitlari tozalanadi, takroriy tekshiruvlarda esa manzilni standartlashtirish va niqobni taqqoslash kifoya. Tahlil va qidiruv jarayonida xotira ajratilmaydi.

## Ishlatish tartibi

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

`parse` yordamida prefiks uzunligi ko‘rsatilgan tarmoq segmentini o‘qish mumkin, shuningdek, `new` orqali manzil va prefiks uzunligini o‘tkazish mumkin. Akslantirilgan manzilning prefiks uzunligidan 96 ni ayirganda natija IPv4 diapazonida bo‘lishi kerak, aks holda tuzish muvaffaqiyatsiz tugaydi. `network` va `prefix` standartlashtirilgan natijani qaytaradi.

`contains` avval tekshiriladigan manzilni standartlashtiradi, so‘ng bir xil oiladagi tarmoq segmenti bilan taqqoslaydi. Shu sababli mahalliy IPv6 ning standart tarmoq segmenti akslantirilgan manzilni o‘z ichiga olmaydi. Dastlabki manzillar oilasining protokol maydonlarini saqlab qolish kerak bo‘lsa, ularning asl qiymatlarini alohida saqlash lozim.
