# DNS paketlərinin sətir formatı üzrə kodlaşdırılması və açılması

`no_std` mühiti üçün DNS paketlərinin kodlaşdırma və açma kitabxanasıdır; `alloc`-dan asılıdır, `serde` və regular ifadələrdən asılı deyil. Mesaj başlığını, sual hissəsini, resurs qeydlərini, domen adlarının sıxılmasını, çox uzun mətnin hissələrə bölünməsini və TCP uzunluq prefiksi çərçivələrini əhatə edir; açma mərhələsində sıxılma göstəricilərinin sıçrayış sayını və istiqamətini ciddi şəkildə məhdudlaşdırır.

## Xüsusiyyətlər

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` və naməlum tip olan `Raw` üçün tam dəstək
- Domen adlarının kodlaşdırılmasında yığımda sabit tutumlu sıxılma cədvəli daxildir, yığımda hash cədvəli tələb olunmur; həmçinin RFC 2782-ə uyğun olaraq `SRV` hədəf domen adlarının sıxılması deaktiv edilir
- Domen adlarının açılmasında sıxılma göstəricilərinin mütləq irəli istiqamətdə istinad etməsi təmin edilir; irəli sıçrayışlar, özünə istinadlar, dövrələr, həddindən artıq sıçrayış sayı, çox uzun etiketlər və çox uzun tam adlar rədd edilir
- Çox uzun `TXT` avtomatik olaraq simvol hissələrinin maksimum uzunluğuna görə bölünərək kodlaşdırılır, açma zamanı itki olmadan birləşdirilir və birbaşa RSA-2048 açıq açarlı qeydləri üçün dəstək verir
- `encode_with_limit` hədd aşdıqda tamamlanmamış qeydləri avtomatik geri götürür, `TC` bayrağını qurur və hər hissənin sayını yeniləyir
- Sıralı açar-deyər saxlama və wild-card prefikslərin geri qayıtması üçün əks istiqamətdə kiçik hərflərdə `reverse_owner_key` və normalaşdırma funksiyası `normalize_name` təqdim olunur
- `hinfo_rfc8482` köməkçi funksiyası ilə quruluş və TCP uzunluq prefiksi çərçivələrinin kodlaşdırılması və açılması təmin olunur

## İstifadə

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Domen adının normalaşdırılması və əks istiqamətdə açarın yaradılması
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Cavab mesaj başlığının qurulması
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Çox uzun TXT-nin avtomatik hissələrə bölünərək kodlaşdırılması, RFC 8482 HINFO və EDNS0 OPT ilə birlikdə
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

  // Kodlaşdırma, açma və TCP çərçivələnməsi
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Paket uzunluğunun məhdudlaşdırılması və TC bayrağının avtomatik qurulması
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Arayüz izahı

### Paketlər və çərçivələr

- `Message::encode`: Tam DNS paketini kodlaşdırır və bayt massivini qaytarır
- `Message::encode_with_limit`: Bayt üzrə maksimum uzunluğa uyğun kodlaşdırır; hədd aşdıqda cari qeydi geri götürür, `TC` bayrağını qurur və sonrakı qeydləri kəsir
- `Message::decode`: Uzunluğu, göstəricilərin təhlükəsizliyini, hər bir qeyd sərhədini və sonrakı baytları yoxlayaraq `Message` kimi açır
- `encode_tcp_frame`: İki baytlıq böyük-uc uzunluq prefiksi əlavə edir; boş paketləri və həddindən artıq uzun paketləri rədd edir
- `decode_tcp_frame_len`: İki baytlıq böyük-uc uzunluq prefiksini oxuyur; kəsilmiş prefiksləri və sıfır uzunluğu rədd edir
- `hinfo_rfc8482`: `CPU` sahəsi `RFC8482`, `OS` sahəsi isə boş olan `HINFO` qeyd yükünü qurur

### Domen adları və mətn

- `normalize_name`: Etiketlərin və tam adın uzunluğunu yoxlayır, son nöqtəni aradan qaldırır və ASCII kiçik hərflərinə çevirir; kök domen adı üçün boş sətir qaytarır
- `reverse_owner_key`: Etiketləri əks istiqamətdə ASCII kiçik hərfləri şəklində çıxarır, aralarında `\0` ayırıcısı qoyur və `\0` ilə bitirir; kök domen adı üçün boş bayt massivini qaytarır
- `encode_txt`: İstənilən uzunluqdakı bayt dilimini uzunluq prefiksləri ilə ayrılmış simvol hissələrinə bölərək buferə yazır; boş girişdə bir sıfır bayt yazır
- `decode_txt`: Ardıcıl simvol hissələrini oxuyaraq itki olmadan bayt massivinə birləşdirir

### Sabitlər və tiplər

- Protokol sabitləri: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` və mesaj başlığı bayraqları `FLAG_*`
- Enumerativ tiplər: `QType`, `RCode`, `RData`, `Error`
- Strukturlar: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
