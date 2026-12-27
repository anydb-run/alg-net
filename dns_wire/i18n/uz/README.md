# DNS xabarlarining satr formatini kodlash va dekodlash

`no_std` muhitidagi DNS xabarlarini kodlash va dekodlash kutubxonasi `alloc` ga bog‘liq bo‘lib, `serde` va muntazam ifodalardan foydalanmaydi. U xabar boshqismi, so‘rov qismi, resurs yozuvlari, domen nomlarini siqish, haddan tashqari uzun matnni bo‘laklash va TCP uzunlik prefiksi ramkalarini qamrab oladi hamda dekodlash bosqichida siqish ko‘rsatkichlari sakrashlari soni va yo‘nalishini qat‘iy cheklaydi.

## Xususiyatlar

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` hamda noma’lum turdagi `Raw`ni to‘liq qo‘llab-quvvatlaydi
- Domen nomlarini kodlashda doimiy yig‘ma sig‘imli siqish jadvali ichki o‘rnatilgan bo‘lib, yuqori xotirada hash-jadval talab qilinmaydi; shuningdek, `SRV` uchun maqsad domen nomlari RFC 2782 ga muvofiq siqishdan chiqariladi
- Domen nomlarini dekodlashda siqish ko‘rsatkichlari faqat qat‘iy oldinga ishora qilishi shart; orqaga sakrash, o‘ziga ishora, halqa, haddan tashqari ko‘p sakrash, haddan tashqari uzun belgi va haddan tashqari uzun to‘liq nomlar rad etiladi
- Haddan tashqari uzun `TXT` avtomatik ravishda belgi bo‘lagining maksimal uzunligi bo‘yicha bo‘linib kodlanadi, dekodlashda esa shikastlanmay qayta birlashtiriladi va RSA-2048 oshkor kalitli yozuvlarni bevosita qo‘llab-quvvatlaydi
- `encode_with_limit` haddan tashqari uzunlikka duch kelganda to‘liq bo‘lmagan yozuvni avtomatik qaytarib, `TC` bayrog‘ini belgilaydi va har bir bo‘lak sonini yangilaydi
- `reverse_owner_key` teskari kichik harfli kalit hamda `normalize_name` normalashtirish funksiyalari taqdim etiladi; ular tartiblangan kalit-qimmat saqlash va wildkard prefikslariga qaytishni osonlashtiradi
- `hinfo_rfc8482` yordamchi funksiyasi `HINFO` yozuvini tuzish hamda TCP uzunlik prefiksi ramkalarini kodlash va dekodlash imkonini beradi

## Ishlatish

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Domen nomini normalashtirish va teskari kalitni hosil qilish
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Javob xabari boshqismasini tuzish
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Haddan tashqari uzun TXTni avtomatik bo‘laklab kodlash, RFC 8482 HINFO va EDNS0 OPTni qo‘shish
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

  // Kodlash, dekodlash va TCP ramkasiga joylashtirish
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Xabar uzunligini cheklash va `TC` bayrog‘ini avtomatik belgilash
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Interfeyslar tavsifi

### Xabarlar va ramkalar

- `Message::encode`: to‘liq DNS xabarini kodlab, baytlar massivini qaytaradi
- `Message::encode_with_limit`: belgilangan bayt chegarasi doirasida kodlaydi; haddan tashqari uzunlikka duch kelganda joriy yozuvni qaytarib, `TC` bayrog‘ini belgilaydi va keyingi yozuvlarni kesib tashlaydi
- `Message::decode`: uzunlik, ko‘rsatkichlar xavfsizligi, har bir yozuv chegarasi va ortiqcha baytlarni tekshirgach, uni `Message` ga dekodlaydi
- `encode_tcp_frame`: ikki baytli katta-endian uzunlik prefiksini qo‘shadi; bo‘sh xabarlar va haddan tashqari uzun xabarlarni rad etadi
- `decode_tcp_frame_len`: ikki baytli katta-endian uzunlik prefiksini o‘qiydi; kesilgan prefiks va nol uzunlikni rad etadi
- `hinfo_rfc8482`: `CPU` qiymati `RFC8482`, `OS` qiymati bo‘sh bo‘lgan `HINFO` yozuvi yukini tuzadi

### Domen nomlari va matnlar

- `normalize_name`: belgilar va to‘liq nom uzunligini tekshiradi, oxirgi yagona nuqtani olib tashlaydi hamda nomni ASCII kichik harflariga o‘giradi; ildiz domen nomi uchun bo‘sh satrni qaytaradi
- `reverse_owner_key`: belgilarni teskari tartibda ASCII kichik harflari shaklida baytlar sifatida chiqaradi, ularni `\0` bilan ajratadi va oxiriga `\0` qo‘shadi; ildiz domen nomi uchun bo‘sh baytlar massivini qaytaradi
- `encode_txt`: istalgan uzunlikdagi baytlar kesimini uzunlik prefiksi bilan belgilangan belgi bo‘laklariga ajratib, buferga yozadi; bo‘sh kirishda bitta nol bayt yozadi
- `decode_txt`: ketma-ket belgi bo‘laklarini o‘qib, ularni shikastlanmay baytlar massiviga qayta birlashtiradi

### Doimiy qiymatlar va turlar

- Protokol doimiy qiymatlari: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` hamda xabar boshqismasining `FLAG_*` bayroqlari
- Enum turlari: `QType`, `RCode`, `RData`, `Error`
- Strukturilar: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
