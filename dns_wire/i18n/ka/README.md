# DNS-პაკეტების სტრიქონული ფორმატის კოდირება და დეკოდირება

`no_std` გარემოსთვის განკუთვნილი DNS-პაკეტების კოდირებისა და დეკოდირების ბიბლიოთეკა, რომელიც დამოკიდებულია `alloc`-ზე, მაგრამ არა `serde`-სა და რეგულარულ გამოსახულებებზე. მოიცავს სათაურის, კითხვის ნაწილის, რესურსის ჩანაწერების, დომენის კომპრესიის, ზედმეტად გრძელი ტექსტის ნაწილებად დაყოფისა და TCP-ის სიგრძის პრეფიქსის ჩარჩოების მუშაობას; დეკოდირების ეტაპზე მკაცრად ზღუდავს კომპრესიის მინიშნებების ნახტომების რაოდენობასა და მიმართულებას.

## მახასიათებლები

- სრულად მხარს უჭერს `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` და უცნობი ტიპის `Raw` ჩანაწერებს
- დომენის კოდირებისთვის აქვს შიდა, ფიქსირებული სტეკის ტევადობის კომპრესიის ცხრილი, რომელსაც არ სჭირდება heap-ზე ჰეშ-ცხრილი; ამასთან, RFC 2782-ის შესაბამისად `SRV`-ის სამიზნე დომენების კომპრესია გამორთულია
- დომენის დეკოდირებისას მკაცრად მოითხოვს, რომ კომპრესიის მინიშნებები მხოლოდ წინ მიმართულებით მიუთითებდნენ; უარყოფს წინ ნახტომებს, თვითრეფერენციებს, ციკლებს, ზღვარგადაცილებულ ნახტომებს, ზედმეტად გრძელ ლეიბლებსა და სრულ სახელებს
- ზედმეტად გრძელი `TXT`-ები ავტომატურად ყოფილიან სიმბოლოების ნაწილების ზღვრის მიხედვით კოდირებად; დეკოდირებისას დაზიანების გარეშე აერთიანდება, რაც უშუალოდ RSA-2048 საჯარო გასაღების ტიპის ჩანაწერების მხარდაჭერას უზრუნველყოფს
- `encode_with_limit` ზღვრის გადაჭარბებისას ავტომატურად აბრუნებს დაუწყებელ ჩანაწერს, აყენებს `TC` ნიშანს და განაახლებს თითოეული ნაწილის მრიცხველებს
- გთავაზობთ `reverse_owner_key` — შებრუნებულ პატარა ასოებში წარმოდგენილ გასაღებს — და `normalize_name` — სახელების ნორმალიზაციის ფუნქციას, რაც აადვილებს დალაგებულ გასაღები-მნიშვნელობის შენახვასა და ველდარდის პრეფიქსებზე უკუდაბრუნებას
- გთავაზობთ `hinfo_rfc8482` — დახმარებითი ფუნქციას კონსტრუქციისთვის — და TCP-ის სიგრძის პრეფიქსის ჩარჩოების კოდირებისა და დეკოდირების მეთოდებს

## გამოყენება

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // დომენის სახელების ნორმალიზაცია და შებრუნებული გასაღებების შექმნა
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // პასუხის სათაურის შექმნა
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // ზედმეტად გრძელი TXT-ის ავტომატური ნაწილებად კოდირება, RFC 8482 HINFO-სა და EDNS0 OPT-თან ერთად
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

  // კოდირება, დეკოდირება და TCP-ის ჩარჩოებში შეფუთვა
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // პაკეტის სიგრძის შეზღუდვა და TC-ის ავტომატური დაყენება
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## ინტერფეისის აღწერა

### პაკეტები და ჩარჩოები

- `Message::encode`: აკოდირებს სრულ DNS-პაკეტს და აბრუნებს ბაიტების მასივს
- `Message::encode_with_limit`: აკოდირებს ბაიტების ზღვრის შესაბამისად; ზღვრის გადაჭარბებისას აბრუნებს მიმდინარე ჩანაწერს, აყენებს `TC` ნიშანს და წყვეტს შემდგომ ჩანაწერებს
- `Message::decode`: შეამოწმებს სიგრძეს, მინიშნებების უსაფრთხოებას, თითოეული ჩანაწერის საზღვრებსა და დამატებით ბაიტებს, შემდეგ კი ადეკოდირებს `Message`-ად
- `encode_tcp_frame`: ამატებს ორბაიტიან, დიდბაიტურ სიგრძის პრეფიქსს; უარყოფს ცარიელ და ზედმეტად გრძელ პაკეტებს
- `decode_tcp_frame_len`: კითხულობს ორბაიტიან, დიდბაიტურ სიგრძის პრეფიქსს; უარყოფს შეწყვეტილ პრეფიქსებსა და ნულოვან სიგრძეს
- `hinfo_rfc8482`: ქმნის `HINFO` ჩანაწერის ტვირთს, რომლის `CPU` არის `RFC8482`, ხოლო `OS` — ცარიელი

### დომენები და ტექსტი

- `normalize_name`: შეამოწმებს ლეიბლებისა და სრული სახელების სიგრძეს, აშორებს ერთადერთ ბოლო წერტილს და გარდაქმნის ASCII-ის პატარა ასოებად; ფესვის დომენისთვის აბრუნებს ცარიელ სტრიქონს
- `reverse_owner_key`: ლეიბლების შებრუნებული თანმიმდევრობით აბრუნებს ASCII-ის პატარა ასოების ბაიტებს, რომლებიც გამიჯნულია `\0`-ით და მთავრდება `\0`-ით; ფესვის დომენისთვის აბრუნებს ცარიელ ბაიტების მასივს
- `encode_txt`: ნებისმიერი სიგრძის ბაიტების სლაისს ყოფს სიგრძის პრეფიქსიანი სიმბოლოების მრავალ ნაწილად და წერს ბუფერში; ცარიელი შეყვანისას წერს ერთ ნულოვან ბაიტს
- `decode_txt`: კითხულობს თანმიმდევრულ სიმბოლოების ნაწილებს და დაზიანების გარეშე აერთიანებს მათ ბაიტების მასივად

### მუდმივები და ტიპები

- პროტოკოლის მუდმივები: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` და სათაურის ნიშნები `FLAG_*`
- ენუმერაციული ტიპები: `QType`, `RCode`, `RData`, `Error`
- სტრუქტურები: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
