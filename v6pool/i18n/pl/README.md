# Pulaprekwisji IPv6 /64 i bezstanowe kodowanie/dekodowanie odwrotnych nazw domen

`v6pool` dostarcza typ wartości prefiksu IPv6 `/64`, omijanie i deterministyczne wywodzenie zarezerwowanych identyfikatorów interfejsów, dwukierunkowe kodowanie/dekodowanie `ip6.arpa.` bez alokacji pamięci oraz bezstanowe kodowanie/dekodowanie nazw hostów odwrotnego DNS z potwierdzeniem kierunku przedniego.

W domyślnej konfiguracji z wyłączonym `std` biblioteka pozostaje dostępna w środowisku `no_std` z `alloc`. Centralne kodowanie i dekodowanie nie zależy od wyrażeń regularnych ani ramek serializacji; hashowanie jest spójnie wykonywane za pomocą [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Użycie

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Konstrukcja prefiksu /64 z adresu i zerowanie bitów hosta.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Poprawny adres IPv6"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Poprawny przedział sieci")
  );

  // Deterministyczne wywodzenie niezarezerwowanego identyfikatora interfejsu.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Dwukierunkowe kodowanie i dekodowanie ip6.arpa. na buforze stosowym.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Bezstanowe dwukierunkowe operacje nazw hostów w kierunku przednim i odwrotnym.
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

## Opis interfejsu

### Prefix64

Przechowuje bajty prefiksu sieci w kolejności big-endian; obsługuje konstruowanie, sprawdzanie przynależności oraz łączenie adresu.

- `from_octets`: konstruuje prefiks `/64` z tablicy bajtów w kolejności big-endian.
- `from_ipv6`: wycina górne 64 bity adresu i maskuje bity hosta.
- `octets`: zwraca tablicę bajtów prefiksu.
- `network`: zwraca bazowy adres sieci z zerowanymi bitami hosta.
- `contains`: sprawdza, czy dany adres należy do bieżącego prefiksu `/64`.
- `compose`: łączy prefiks z identyfikatorem interfejsu w pełny adres IPv6.

### Omijanie i wywodzenie zarezerwowanych identyfikatorów

- `is_reserved_iid`: oznacza anycast routera podsieci `0`, domyślną bramę `1`, bity niższe zerowe, zarezerwowany zakres RFC 5453, zakres anycast podsieci RFC 2526 oraz zarezerwowany zakres IANA dla Ethernet EUI-64.
- `derive_iid`: na podstawie numeru domeny i rzędu wywodzi deterministycznie niezarezerwowany identyfikator interfejsu za pomocą `ihash::hash64`.
- `iid_from_seed`: deterministycznie mapuje dowolny klucz na niezarezerwowany identyfikator interfejsu.

### Odwrotne nazwy domen ip6.arpa.

- `IP6_ARPA_MAX_LEN`: stała długość bajtowa standardowej nazwy odwrotnej domeny `ip6.arpa.` w małych literach.
- `encode_ip6_arpa`: zapisuje odwrócone małe półbajty oraz sufiks `.ip6.arpa.` do bufora stosowego dostarczonego przez wywołującego, bez alokacji na stercie.
- `decode_ip6_arpa`: parsuje nazwę domeny `ip6.arpa` bez rozróżniania wielkości liter, dopuszcza pojedynczą kropkę końcową lub jej brak, odrzuca nieprawidłowe znaki, niestandardową liczbę półbajtów i błędny sufiks.

### Bezstanowe kodowanie i dekodowanie nazw hostów

Wykorzystuje format `v6-<16-znakowy hex w małych literach>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: sprawdza znaki zgodne z konwencją nazw domen dla etykiet i domeny głównej, ograniczenia dotyczące niepustości i długości; po normalizacji do małych liter zwraca nazwę hosta.
- `decode_fcrdns`: parsuje nazwę hosta bez rozróżniania wielkości liter, dopuszcza pojedynczą kropkę końcową; po zweryfikowaniu domeny głównej i etykiet zwraca etykietę hosta w małych literach oraz identyfikator interfejsu.
