# İki yığınlı ünvanların şəbəkə seqmentinə uyğunluğu

`CidrNet` IPv6-ya çevrilmiş IPv4 ünvanlarını və nativ IPv4 ünvanlarını eyni ünvan ailəsində müqayisə edir. Qurularkən host bitləri təmizlənir, təkrar yoxlama zamanı isə yalnız ünvanı normallaşdırmaq və maskanı müqayisə etmək kifayətdir. Təhlil və sorğu zamanı heç bir yaddaş ayrılmır.

## İstifadə qaydası

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

`parse` vasitəsilə prefiks uzunluğu ilə birlikdə şəbəkə seqmentini oxumaq, həmçinin `new` vasitəsilə ünvanı və prefiks uzunluğunu ötürmək mümkündür. Çevrilmiş ünvanın prefiks uzunluğundan 96 çıxıldıqda nəticə mütləq IPv4 diapazonuna düşməlidir, əks halda quruluş uğursuz olacaq. `network` və `prefix` normallaşdırılmış nəticəni qaytarır.

`contains` əvvəlcə yoxlanılacaq ünvanı normallaşdırır, sonra isə eyni ailəyə aid şəbəkə seqmentləri ilə müqayisə edir. Buna görə də nativ IPv6-un standart şəbəkə seqmenti də çevrilmiş ünvanı əhatə etmir. İlkin ünvan ailəsinə aid protokol sahələrini saxlamaq üçün ilkin qiymətlər ayrıca qeyd edilməlidir.
