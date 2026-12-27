# mail_auth_core

ຫໍານັກປະກອບພື້ນຖານສຳລັບການຢືນຢັນອີເມວແບບບໍ່ມີ IO ໂດຍສິ້ນເຊີງ, ກວມເອົາ DKIM, SPF ກົນຈັກສະຖານະແບບກ້າວເກັບກ້າວ ແລະ DMARC ການວິເຄາະ ແລະ ການຈັບຄູ່ນະໂຍບາຍ, ບໍ່ອາໄສນິພົດປົກກະຕິ ແລະ serde.

## ຄວາມສາມາດຫຼັກ

- ກະແຈ DKIM ແລະ ການເຊັນ: ຮອງຮັບ RSA-2048-SHA256 ແລະ Ed25519-SHA256, ກະແຈສ່ວນຕົວ RSA ສາມາດເຂົ້າລະຫັດແບບກະທັດຮັດເປັນຈຳນວນປະສົມສູງແບບ big-endian ຂະໜາດ 256 ໄບທີ່ຄົງທີ່ `p || q` ແລະ ຟື້ນຟູກັບຄືນໄດ້ຢ່າງບໍ່ສູນເສຍທັງສອງທິດ
- ການເຮັດ DKIM ເປັນມາດຕະຖານ ແລະ ການກວດສອບການເຊັນ: ວິເຄາະຫົວຂໍ້ການເຊັນໂດຍບໍ່ໃຊ້ນິພົດປົກກະຕິ, ຮອງຮັບການເຮັດໃຫ້ຫົວຂໍ້ ແລະ ເນື້ອໃນເປັນມາດຕະຖານແບບ `relaxed` ແລະ `simple`, ການຟື້ນຟູຫົວຂໍ້ທີ່ຖືກຫົດ, ການເລືອກຫົວຂໍ້ທີ່ຊື່ຊ້ຳຈາກລຸ່ມຂຶ້ນເທິງ ແລະ ການກວດສອບດ້ວຍ TXT / ໄບຂອງກະແຈສາທາລະນະດັ້ງເດີມ
- SPF ກົນຈັກສະຖານະແບບກ້າວເກັບກ້າວ: ດຳເນີນການຄິດໄລ່ກົນໄກ ແລະ ຕົວດັດແປງຂອງ `v=spf1` ໂດຍບໍ່ມີ IO, ປະຕິບັດຢ່າງເຂັ້ມງວດໂດຍສຳຜັດ DNS ສູງສຸດ 10 ຄັ້ງ ແລະ ການຕັດການສຳຜັດຫວ່າງສູງສຸດ 2 ຄັ້ງ
- DMARC ການວິເຄາະ ແລະ ການຈັບຄູ່ນະໂຍບາຍ: ວິເຄາະແທັກ `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf`, ຮອງຮັບການຈັບຄູ່ໂດເມນອົງກອນແບບເຂັ້ມງວດ ແລະ ແບບຍືດຍຸ່ນ ພ້ອມທັງຟັງຊັນສະກັດໂດເມນອົງກອນທີ່ກຳນົດເອງ
- ການຕັດຄຸນສົມບັດຕາມຄວາມຕ້ອງການ: ຮອງຮັບ `send` + `verify` ເປັນຄ່າເລີ່ມຕົ້ນ, ຫຼື ສາມາດເປີດໃຊ້ແຕ່ `send` ຫຼື `verify` ອັນດຽວກໍໄດ້

## ຕົວຢ່າງການໃຊ້ງານ

```rust
use std::net::{IpAddr, Ipv4Addr};

use mail_auth_core::{
  DkimKey, DkimSigner, DmarcPolicy, RsaKeyPair, SpfDnsAnswer, SpfEval, SpfQueryKind, SpfStep,
  ed25519_from_seed, rsa_pq_from_bytes, rsa_pq_to_bytes, verify_dkim_msg,
};

fn run() -> mail_auth_core::Result<()> {
  let raw_msg = b"From: alice@mail.example.com\r\n\
To: bob@example.org\r\n\
Subject: Hello\r\n\
\r\n\
Plain message body.  \r\n\r\n";

  // 1. RSA-2048 ການສົ່ງອອກ ແລະ ຟື້ນຟູ (p, q) ແບບກະທັດຮັດ ພ້ອມ DKIM ການເຊັນ ແລະ ກວດສອບແບບໄປ-ກັບ
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 ການເຊັນ ແລະ ກວດສອບແບບໄປ-ກັບ
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF ກົນຈັກສະຖານະແບບກ້າວເກັບກ້າວ ໂດຍບໍ່ມີ IO
  let client_ip = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 12));
  let mut spf = SpfEval::new(client_ip, "example.com");
  let spf_outcome = loop {
    match spf.step() {
      SpfStep::NeedDns { qtype, name } => {
        let answer = match (qtype, name.as_str()) {
          (SpfQueryKind::Txt, "example.com") => {
            SpfDnsAnswer::Txt(vec!["v=spf1 ip4:198.51.100.0/24 -all".to_owned()])
          }
          _ => SpfDnsAnswer::NotFound,
        };
        spf.feed_dns(answer);
      }
      SpfStep::Done(outcome) => break outcome,
    }
  };
  println!("SPF outcome: {spf_outcome:?}");

  // 4. DMARC ການວິເຄາະນະໂຍບາຍ ແລະ ການຕັດສິນການຈັບຄູ່
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
