# Pool di prefissi IPv6 /64 e codifica/decodifica stateless del dominio inverso

`v6pool` fornisce un tipo per i valori di prefisso IPv6 `/64`, l'evitamento e la derivazione deterministica di identificatori di interfaccia riservati, la codifica/decodifica bidirezionale senza allocazione di `ip6.arpa.` nonché la codifica/decodifica stateless dei nomi host DNS inversi con conferma diretta.

Anche quando `std` è disattivato per default, è comunque utilizzabile in ambienti `no_std` con `alloc`. La codifica/decodifica di base non dipende da espressioni regolari né da framework di serializzazione; per l'hashing si utilizza uniformemente [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Utilizzo

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Costruire un prefisso /64 da un indirizzo e azzerare i bit dell'host.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("indirizzo IPv6 valido"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("rete valida")
  );

  // Derivare in modo deterministico un identificatore di interfaccia non riservato.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Eseguire la codifica/decodifica bidirezionale di ip6.arpa. su un buffer di stack.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Passare in entrambe le direzioni tra nomi host stateless diretti e inversi.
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

## Descrizione delle interfacce

### Prefix64

Conserva i byte del prefisso di rete in ordine big-endian e supporta la costruzione, il controllo di appartenenza e la concatenazione di indirizzi.

- `from_octets`: costruisce un prefisso `/64` da un array di byte in ordine big-endian.
- `from_ipv6`: estrae i 64 bit più significativi dell'indirizzo e maschera i bit dell'host.
- `octets`: restituisce l'array di byte del prefisso.
- `network`: restituisce l'indirizzo di base della rete con i bit dell'host azzerati.
- `contains`: verifica se un indirizzo appartiene al prefisso `/64` corrente.
- `compose`: combina il prefisso e l'identificatore di interfaccia per formare un indirizzo IPv6 completo.

### Evitamento e derivazione di identificatori riservati

- `is_reserved_iid`: contrassegna l'anycast di sottorete `0`, il gateway predefinito `1`, i bit inferiori tutti a zero, i segmenti riservati da RFC 5453, i segmenti anycast di sottorete di RFC 2526 e i segmenti riservati da IANA per gli EUI-64 Ethernet.
- `derive_iid`: combina un numero di dominio e un valore algebrico per derivare in modo deterministico un identificatore di interfaccia non riservato tramite `ihash::hash64`.
- `iid_from_seed`: mappa in modo deterministico un seed arbitrario a un identificatore di interfaccia non riservato.

### Dominio inverso ip6.arpa.

- `IP6_ARPA_MAX_LEN`: lunghezza fissa in byte del dominio inverso standard `ip6.arpa.` in minuscolo.
- `encode_ip6_arpa`: scrive in un buffer di stack fornito dal chiamante i nibble invertiti in minuscolo e il suffisso `.ip6.arpa.`, senza allocazioni heap.
- `decode_ip6_arpa`: analizza in modo case-insensitive il dominio `ip6.arpa`, consentendo la presenza o meno di un singolo punto finale e rifiutando caratteri non validi, un numero non standard di nibble e suffissi errati.

### Codifica/decodifica stateless dei nomi host

Adotta il formato `v6-<16 cifre esadecimali in minuscolo>.<host_label>.v6.<root_base>`.

- `encode_fcrdns`: verifica che i label e il dominio di base rispettino le restrizioni sui caratteri validi per i domini, non siano vuoti e abbiano la lunghezza corretta; normalizza in minuscolo e restituisce il nome host.
- `decode_fcrdns`: analizza in modo case-insensitive il nome host, consentendo un singolo punto finale; dopo aver verificato il dominio di base e i label, restituisce il label dell'host in minuscolo e l'identificatore di interfaccia.
