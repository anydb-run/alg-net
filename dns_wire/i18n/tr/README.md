# DNS mesajı satır formatı kodlama ve kod çözme

`no_std` ortamı için bir DNS mesajı kodlama ve kod çözme kütüphanesi; `alloc` bağımlılığına sahiptir, `serde` ve düzenli ifadelerden bağımsızdır. Başlık, sorgu bölümü, kaynak kaydı, alan adı sıkıştırması, aşırı uzun metin parçalama ve TCP uzunluk önekli çerçeveleri kapsar; ayrıca kod çözme aşamasında sıkıştırma işaretçisi atlama sayısını ve yönünü sıkı bir şekilde sınırlar.

## Özellikler

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` ve bilinmeyen tür `Raw` için tam destek
- Alan adı kodlaması için yığıt üzerinde sabit kapasiteli bir sıkıştırma tablosu dahildir, yığın üzerinde hash tablosuna gerek yoktur; ayrıca `SRV` hedef alan adları için RFC 2782 uyarınca sıkıştırma devre dışı bırakılır
- Alan adı kod çözme, sıkıştırma işaretçilerinin zorunlu olarak ileri yönde geriye işaret etmesini gerektirir; ileri atlama, kendi kendine referans, döngü, aşırı atlama sayısı, aşırı uzun etiketler ve aşırı uzun tam adlar reddedilir
- Aşırı uzun `TXT` kayıtları, karakter segmenti üst sınırına göre otomatik olarak bölünerek kodlanır; kod çözme sırasında kayıpsız birleştirilir ve RSA-2048 genel anahtar türü kayıtları doğrudan destekler
- `encode_with_limit` fonksiyonu, üst sınırı aştığında tamamlanmamış kayıtları otomatik olarak geri alır, `TC` bayrağını ayarlar ve her bölümün sayısını günceller
- Sıralı anahtar-değer depolama ve joker karakter öneklerine geri dönme kolaylığı için `reverse_owner_key` ters sıralı küçük harf anahtarı ile `normalize_name` normalleştirme fonksiyonu sağlanır
- `hinfo_rfc8482` yardımcı fonksiyonu ile TCP uzunluk önekli çerçeve kodlama ve kod çözme sağlanır

## Kullanım

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Alan adı normalleştirme ve ters sıralı anahtar oluşturma
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Yanıt başlığı oluşturma
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Aşırı uzun TXT'nin otomatik olarak parçalara ayrılarak kodlanması, RFC 8482 HINFO ve EDNS0 OPT ile birlikte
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

  // Kodlama, kod çözme ve TCP çerçeve sarmalama
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Mesaj uzunluğunu sınırlama ve TC bayrağını otomatik olarak ayarlama
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Arayüz Açıklamaları

### Mesajlar ve Çerçeveler

- `Message::encode`: Tam bir DNS mesajını kodlar ve bayt dizisi olarak döndürür
- `Message::encode_with_limit`: Belirtilen bayt üst sınırına göre kodlar; sınırı aştığında mevcut kaydı geri alır, `TC` bayrağını ayarlar ve sonraki kayıtları keser
- `Message::decode`: Uzunluk, işaretçi güvenliği, her bir kayıt sınırı ve sondaki baytları doğruladıktan sonra `Message` olarak kod çözer
- `encode_tcp_frame`: İki baytlık büyük-endian uzunluk öneki ekler; boş mesajları ve aşırı uzun mesajları reddeder
- `decode_tcp_frame_len`: İki baytlık büyük-endian uzunluk öneki okur; kesilmiş önekleri ve sıfır uzunluğu reddeder
- `hinfo_rfc8482`: `CPU` değeri `RFC8482` ve `OS` değeri boş olan bir `HINFO` kayıt yükü oluşturur

### Alan Adları ve Metin

- `normalize_name`: Etiket ve tam ad uzunluğunu doğrular, sondaki tek bir noktayı kaldırır ve ASCII küçük harfe dönüştürür; kök alan adı için boş dize döndürür
- `reverse_owner_key`: Etiketleri ters sırayla ASCII küçük harf baytları olarak çıktı verir, aralarına `\0` koyar ve `\0` ile bitirir; kök alan adı için boş bayt dizisi döndürür
- `encode_txt`: Herhangi bir uzunluktaki bayt dilimini, uzunluk önekli karakter segmentlerine ayırarak arabelleğe yazar; boş girdi için tek bir sıfır baytı yazar
- `decode_txt`: Ardışık karakter segmentlerini okur ve kayıpsız bir şekilde birleştirerek bayt dizisi olarak döndürür

### Sabitler ve Tipler

- Protokol sabitleri: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` ve başlık bayrakları `FLAG_*`
- Enum tipleri: `QType`, `RCode`, `RData`, `Error`
- Struct'lar: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
