# Κωδικοποίηση και αποκωδικοποίηση της μορφής γραμμής μηνυμάτων DNS

Βιβλιοθήκη κωδικοποίησης/αποκωδικοποίησης μηνυμάτων DNS για περιβάλλον `no_std`· εξαρτάται από το `alloc` και όχι από `serde` ή κανονικές εκφράσεις. Καλύπτει την κεφαλίδα, το τμήμα ερωτήματος, τις καταγραφές πόρων, τη συμπίεση ονομάτων τομέα, τη διαχωρισμή υπερβολικά μεγάλων κειμένων και τα πλαίσια με προθήκη μήκους TCP, ενώ κατά το στάδιο αποκωδικοποίησης επιβάλλει αυστηρά όρια στον αριθμό και την κατεύθυνση των μεταβολών των δείκτων συμπίεσης.

## Χαρακτηριστικά

- Πλήρης υποστήριξη των τύπων `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` και του αγνώστου τύπου `Raw`
- Η κωδικοποίηση ονομάτων τομέα διαθέτει ενσωματωμένο πίνακα συμπίεσης σταθερής χωρητικότητας στο στοίβα, χωρίς ανάγκη για πίνακα αλληλουχιών στη σωρεία, και απενεργοποιεί τη συμπίεση για τα ονόματα-στόχους `SRV` σύμφωνα με το RFC 2782
- Η αποκωδικοποίηση ονομάτων τομέα επιβάλλει αυστηρά προώδη αναφορά των δείκτων συμπίεσης· απορρίπτει αναφορές προς το μέλλον, αυτοαναφορές, κύκλους, υπερβολικό αριθμό μεταβολών, υπερβολικά μεγάλες ετικέτες και υπερβολικά μεγάλα πλήρη ονόματα
- Τα υπερβολικά μεγάλα `TXT` διαχωρίζονται αυτόματα σε τμήματα σύμφωνα με το όριο μήκους χαρακτήρα κατά την κωδικοποίηση· κατά την αποκωδικοποίηση συνενώνονται χωρίς απώλειες, υποστηρίζοντας απευθείας καταγραφές τύπου δημόσιου κλειδιού RSA-2048
- Το `encode_with_limit` ανακαλεί αυτόματα τις μη ολοκληρωμένες καταγραφές κατά την υπέρβαση του ορίου, ορίζει το σηματωμένο `TC` και ενημερώνει τους αριθμητές των τμημάτων
- Παρέχει τη λειτουργία `reverse_owner_key` για αντεστραμμένα πεζά κλειδιά και τη `normalize_name` για κανονικοποίηση, διευκολύνοντας την ταξινόμητη αποθήκευση ζευγών κλειδί-τιμή και την υποχώρηση σε προθήκες με σύμβολο γενίκευσης
- Παρέχει το βοηθητικό `hinfo_rfc8482` και κωδικοποίηση/αποκωδικοποίηση πλαισίων με προθήκη μήκους TCP

## Χρήση

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Κανονικοποίηση ονόματος τομέα και δημιουργία αντεστραμμένου κλειδιού
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Δημιουργία κεφαλίδας μηνύματος απόκρισης
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Αυτόματος διαχωρισμός σε τμήματα για υπερβολικά μεγάλα TXT, μαζί με HINFO (RFC 8482) και EDNS0 OPT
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

  // Κωδικοποίηση/αποκωδικοποίηση και συσκευασία σε πλαίσια TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Περιορισμός μήκους μηνύματος και αυτόματη οριοθέτηση TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Περιγραφή διεπαφής

### Μηνύματα και πλαίσια

- `Message::encode`: κωδικοποιεί πλήρες μήνυμα DNS και επιστρέφει πίνακα byte
- `Message::encode_with_limit`: κωδικοποιεί σύμφωνα με όριο byte· κατά υπέρβαση, ανακαλεί την τρέχουσα καταγραφή, ορίζει `TC` και περικόπτει τις επόμενες καταγραφές
- `Message::decode`: ελέγχει μήκος, ασφάλεια δείκτων, όρια καταγραφών ανά τμήμα και τυχόν επιπλέον byte πριν αποκωδικοποιήσει σε `Message`
- `encode_tcp_frame`: προσθέτει προθήκη μήκους δύο byte σε μορφή big-endian· απορρίπτει κενά ή υπερβολικά μεγάλα μηνύματα
- `decode_tcp_frame_len`: διαβάζει προθήκη μήκους δύο byte σε μορφή big-endian· απορρίπτει περικομμένες προθήκες ή μήκος μηδέν
- `hinfo_rfc8482`: δημιουργεί φορτίο καταγραφής `HINFO` με `CPU` = `RFC8482` και `OS` = κενό

### Ονόματα τομέα και κείμενο

- `normalize_name`: ελέγχει μήκος ετικετών και πλήρους ονόματος, αφαιρεί ένα τυχόν τελικό σημείο και μετατρέπει σε πεζά ASCII· για το ριζικό όνομα επιστρέφει κενή συμβολοσειρά
- `reverse_owner_key`: παράγει τα πεζά ASCII byte των ετικετών σε αντεστραμμένη σειρά, διαχωρισμένα και καταλήγοντα με `\0`· για το ριζικό όνομα επιστρέφει κενό πίνακα byte
- `encode_txt`: διαχωρίζει τεμάχιο byte οποιουδήποτε μήκους σε πολλαπλά τμήματα χαρακτήρων με προθήκη μήκους και τα γράφει σε buffer· για κενή είσοδο γράφει ένα μόνο byte μηδέν
- `decode_txt`: διαβάζει συνεχόμενα τμήματα χαρακτήρων και τα συνενώνει χωρίς απώλειες σε πίνακα byte

### Σταθερές και τύποι

- Σταθερές πρωτοκόλλου: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` και οι σηματωμένοι κεφαλίδας `FLAG_*`
- Τύποι enum: `QType`, `RCode`, `RData`, `Error`
- Δομές: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
