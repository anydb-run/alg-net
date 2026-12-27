# Çavkanîya prefixên IPv6 /64 û kodkirin-vekodkirina navên domainê yên berevajî yên bêrewş

`v6pool` cureyên nirxên prefixên IPv6 `/64`, dûrxistina nîşanderên interfaceyê yên veqetandî û derxistina diyarkirî, kodkirin û vekodkirina heralî ya `ip6.arpa.` bê veqetandina çavkaniyan, û kodkirin û vekodkirina bêrewş a navên hostê yên DNS-a berevajî bi piştrastkirina pêşveçûnê peyda dike.

Herçiqas `std` bi awayê bingehîn girtî be jî, ew dikare di hawîrdora `no_std` bi `alloc` de were bikaranîn. Kodkirin û vekodkirina bingehîn bi rêzikên asayî an çarçoveyên serialîzasyonê ve girêdayî nîne; ji bo hashkirinê bi awayekî yekgirtî [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) tê bikaranîn.

## Bikaranîn

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Ji navnîşanê prefixa /64 ava bike û bitên hostê sifir bike.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Navnîşaneke IPv6 ya qanûnî"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Beşeke torê ya qanûnî")
  );

  // Nîşanderê interfaceyê yê ne-veqetandî bi awayekî diyarkirî derxe.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Li ser tampona stackê kodkirin û vekodkirina heralî ya ip6.arpa. pêk bîne.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Bi awayekî bêrewş navên hostê yên pêşveçûnê û berevajî heralî veguhezîne.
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

## Şîroveya interfaceyê

### Prefix64

Byteên prefixa torê yên bi rêza big-endian diparêze û avakirin, kontrolkirina hebûnê û pêvekirina navnîşanan piştgirî dike.

- `from_octets`: Ji rêzebytekî big-endian prefixa `/64` ava dike.
- `from_ipv6`: 64 bitên jorîn ên navnîşanê distîne û bitên hostê veqetîne.
- `octets`: Rêzebytekî prefixê vedigere.
- `network`: Navnîşana bingehîn a beşa torê ya bi bitên hostê sifirbûyî vedigere.
- `contains`: Destnîşan dike ka navnîşan bi prefixa `/64` a heyî re têkildar e an na.
- `compose`: Prefix û nîşanderê interfaceyê bi hev re dike navnîşaneke IPv6 ya temam.

### Dûrxistina nîşanderên veqetandî û derxistina wan

- `is_reserved_iid`: Nîşanderên veqetandî yên wekî multicast-a routerê ya subnetê `0`, gateway-a bingehîn `1`, hemû bitên jêrîn sifir, beşên veqetandî yên RFC 5453, beşên multicast-a subnetê yên RFC 2526 û beşên veqetandî yên EUI-64 ên Ethernetê yên IANA nîşan dide.
- `derive_iid`: Bi hejmarên domainê û hejmarên cebirî re, bi `ihash::hash64` nîşanderê interfaceyê yê ne-veqetandî bi awayekî diyarkirî derdixe.
- `iid_from_seed`: Her cure seedê bi awayekî diyarkirî vediguhezîne nîşanderê interfaceyê yê ne-veqetandî.

### Domaina berevajî ya ip6.arpa.

- `IP6_ARPA_MAX_LEN`: Dirêjahiya sabît a byteyan a domaina berevajî ya standard bi tîpên biçûk `ip6.arpa.`.
- `encode_ip6_arpa`: Di tampona stackê ya ji aliyê bangker ve peydakirî de nîv-byteyên berevajî yên bi tîpên biçûk û paşveçûna `.ip6.arpa.` dinivîse, bê veqetandina heapê.
- `decode_ip6_arpa`: Domaina `ip6.arpa` bêyî guhertina tîpan analîz dike; hem bi hem jî bê xaleke dawiyê dihêle, lê karakterên neqanûnî, hejmarên ne-standard ên nîv-byteyan û paşveçûnên xelet red dike.

### Kodkirin û vekodkirina bêrewş a navên hostê

Formatê `v6-<16-bit hex-a biçûk>.<host_label>.v6.<root_base>` bi kar tîne.

- `encode_fcrdns`: Karakterên qanûnî yên domainê, vala nebûn û sînorên dirêjahiyê yên labelan û domaina bingehîn kontrol dike, wan bi tîpên biçûk standardîze dike û navê hostê derdixe.
- `decode_fcrdns`: Navê hostê bêyî guhertina tîpan analîz dike û xaleke dawiyê dihêle; piştî kontrolkirina domaina bingehîn û labelan, labela hostê ya bi tîpên biçûk û nîşanderê interfaceyê vedigere.
