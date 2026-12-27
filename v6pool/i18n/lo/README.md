# ກຸ່ມຄຳນຳໜ້າ IPv6 /64 ແລະ ການລະຫັດ/ຖອດລະຫັດຊື່ໂດເມນຍ້ອນກັບແບບບໍ່ມີສະຖານະ

`v6pool` ສະໜອງປະເພດຄ່າຄຳນຳໜ້າ IPv6 `/64`, ການຫຼີກລ່ຽງຕົວລະບຸສ່ວນຕໍ່ທີ່ສະຫງວນໄວ້ ແລະ ການຜະລິດແບບກຳນົດແນ່ນອນ, ການເຂົ້າລະຫັດ-ຖອດລະຫັດສອງທິດທາງແບບບໍ່ຈັດສັນຂອງ `ip6.arpa.`, ແລະ ການເຂົ້າລະຫັດ-ຖອດລະຫັດຊື່ໂຮສ DNS ຍ້ອນກັບແບບຢືນຢັນລ່ວງໜ້າແບບບໍ່ມີສະຖານະ.

ເມື່ອປິດ `std` ເປັນຄ່າເລີ່ມຕົ້ນ ຍັງສາມາດໃຊ້ໃນສະພາບແວດລ້ອມ `no_std` ບວກ `alloc` ໄດ້. ການເຂົ້າລະຫັດ ແລະ ຖອດລະຫັດຫຼັກບໍ່ຂຶ້ນກັບ regex ແລະ ເຟຣມເວີກການຊີຣິອະລິເຊຊັນ, ການ hash ໃຊ້ [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) ຢ່າງເປັນເອກະພາບ.

## ການນຳໃຊ້

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // ສ້າງຄຳນຳໜ້າ /64 ຈາກທີ່ຢູ່ ແລະ ເຮັດໃຫ້ບິດເຈົ້າບ້ານເປັນສູນ。
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("ທີ່ຢູ່ IPv6 ທີ່ຖືກຕ້ອງ"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("ເຄືອຂ່າຍຍ່ອຍທີ່ຖືກຕ້ອງ")
  );

  // ການຜະລິດຕົວລະບຸການເຊື່ອມຕໍ່ທີ່ບໍ່ສະຫງວນແບບກຳນົດແນ່ນອນ.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // ດຳເນີນການເຂົ້າລະຫັດ/ຖອດລະຫັດສອງທິດທາງ ip6.arpa. ເທິງບັບເຟີ stack.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // ການໄປ-ກັບສອງທິດທາງຂອງຊື່ໂຮສທາງໜ້າ ແລະ ທາງກັບ ແບບບໍ່ມີສະຖານະ.
  let fqdn = encode_fcrdns(iid, "mx1", "example.com")?;
  assert_eq!(
    decode_fcrdns(&fqdn, "example.com"),
    Some(("mx1".into(), iid))
  );

  println!("addr={addr}");
  println!("arpa={arpa}");
  println!("fqdn={fqdn}");
  Ok(())
}
```

## ຄຳອະທິບາຍຂອງອິນເຕີເຟສ

### Prefix64

ເກັບຮັກສາໄບຕ໌ຄຳນຳໜ້າເຄືອຂ່າຍແບບ big-endian, ຮອງຮັບການສ້າງ, ການກວດສອບການບັນຈຸ ແລະ ການຕໍ່ທີ່ຢູ່.

- `from_octets`：ສ້າງຄຳນຳໜ້າ `/64` ຈາກອາເຣໄບຕ໌ແບບ big-endian.
- `from_ipv6`：ດຶງ 64 ບິດສູງຂອງທີ່ຢູ່ ແລະ ປິດບັງບິດເຈົ້າພາບ。
- `octets`：ສົ່ງຄືນແຖວໄບຕ໌ຂອງຄຳນຳໜ້າ。
- ສົ່ງຄືນທີ່ຢູ່ຖານຂອງສ່ວນເຄືອຂ່າຍທີ່ຕັ້ງບິດໂຮສໃຫ້ເປັນສູນ。
- ກວດສອບວ່າທີ່ຢູ່ເປັນຂອງຄຳນຳໜ້າ `/64` ປັດຈຸບັນ ຫຼືບໍ່。
- ນຳຄຳນຳໜ້າ ແລະ ຕົວກຳນົດອິນເຕີເຟສ ມາປະກອບເປັນທີ່ຢູ່ IPv6 ທີ່ສົມບູນ。

### ການຫຼີກລ່ຽງ ແລະ ການສະກັດຕົວລະບຸທີ່ສະຫງວນ

- `is_reserved_iid`: ກຳນົດ subnet router anycast `0`, default gateway `1`, ບິດຕ່ຳທັງໝົດເປັນສູນ, ສ່ວນທີ່ສະຫງວນ RFC 5453, ສ່ວນ subnet anycast RFC 2526 ແລະ ສ່ວນທີ່ສະຫງວນ IANA Ethernet EUI-64.
- `derive_iid`: ລວມຕົວເລກໂດເມນ ແລະ ລຸ້ນ, ຜ່ານ `ihash::hash64` ສະກັດຕົວລະບຸການໂຕ້ຕອບທີ່ບໍ່ໄດ້ສະຫງວນຢ່າງກຳນົດໄດ້。
- `iid_from_seed`: ຈັບຄູ່ເມັດໃດໆໄປສູ່ຕົວລະບຸການໂຕ້ຕອບທີ່ບໍ່ໄດ້ສະຫງວນຢ່າງກຳນົດໄດ້。

### ip6.arpa. ໂດເມນຍ້ອນກັບ

- `IP6_ARPA_MAX_LEN`：ຄວາມຍາວໄບຕ໌ຄົງທີ່ຂອງໂດເມນຍ້ອນກັບ `ip6.arpa.` ໃນຮູບແບບຕົວພິມນ້ອຍມາດຕະຖານ。
- `encode_ip6_arpa`: ຂຽນ nibble ຍ້ອນຫຼັງຕົວນ້ອຍ ແລະ ຄໍາຕໍ່ທ້າຍ `.ip6.arpa.` ລົງໃນ stack buffer ທີ່ຜູ້ເອີ້ນສະໜອງໃຫ້, ບໍ່ມີການຈັດສັນ heap.
- `decode_ip6_arpa`: ແປງຊື່ໂດເມນ `ip6.arpa` ໂດຍບໍ່ສົນຕົວພິມນ້ອຍ-ໃຫຍ່, ອະນຸຍາດໃຫ້ມີ ຫຼື ບໍ່ມີຈຸດທ້າຍດຽວ, ປະຕິເສດຕົວອັກສອນທີ່ບໍ່ຖືກຕ້ອງ, ຈໍານວນ nibble ທີ່ບໍ່ເປັນມາດຕະຖານ ແລະ ຄໍາຕໍ່ທ້າຍທີ່ຜິດ.

### ການເຂົ້າລະຫັດ ແລະ ຖອດລະຫັດຊື່ໂຮສແບບບໍ່ມີສະຖານະ

ໃຊ້ຮູບແບບ `v6-<16位小写hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: ກວດສອບອັກສອນຕາມມາດຕາຊື່ເດືອນ, ເງື່ອນໄຂບໍ່ເປັນຫົວ ແລະ ຕົ້ນໄລຍະ ຂອງ label ແລະ root domain, ຄ່ອນໄປເປັນຕົວອັກສອນນ້ອຍ ແລ້ວອອກຊື່ໄຊເຊີ.
- `decode_fcrdns`：ຕັກສະເປກຊື່ໂຮດສ໌ແບບບໍ່ອ່ອນໄຫວຕໍ່ຂະໜາດອັກສອນ ແລະ ຍອມຮັບຈຸດສຸດທ້າຍໜຶ່ງຕົວ, ກວດກາດ່ອເມນຫຼັກ ແລະ ແທກ ແລ້ວຍ້ອນຄືນແທກໂຮດສ໌ອັກສອນລຶ່ງ ແລະ ຕົວປະກອບໂຫຼດ。
