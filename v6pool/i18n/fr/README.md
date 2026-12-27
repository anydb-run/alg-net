# Pool de préfixes IPv6 /64 et encodage/décodage sans état des domaines inversés

`v6pool` fournit un type de valeur de préfixe IPv6 `/64`, l'évitement des identifiants d'interface réservés avec dérivation déterministe, un encodage/décodage bidirectionnel sans allocation pour `ip6.arpa.`, ainsi qu'un encodage/décodage sans état des noms d'hôte DNS directs et inversés.

Même lorsque `std` est désactivé par défaut, il reste utilisable dans un environnement `no_std` avec `alloc`. L'encodage/décodage principal ne dépend ni des expressions régulières ni des frameworks de sérialisation ; le hachage est uniformément assuré par [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md).

## Utilisation

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // Construire un préfixe /64 à partir d'une adresse et mettre à zéro les bits d'hôte.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("Adresse IPv6 valide"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("Segment réseau valide")
  );

  // Dérivation déterministe d'un identifiant d'interface non réservé.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // Exécuter l'encodage/décodage bidirectionnel de ip6.arpa. sur un tampon de pile.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // Allers-retours bidirectionnels sans état entre noms d'hôte directs et inversés.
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

## Description de l'interface

### Prefix64

Conserve les octets du préfixe réseau en ordre big-endian ; prend en charge la construction, la vérification d'appartenance et la concaténation d'adresses.

- `from_octets` : construit un préfixe `/64` à partir d'un tableau d'octets en ordre big-endian.
- `from_ipv6` : extrait les 64 bits supérieurs de l'adresse et masque les bits d'hôte.
- `octets` : renvoie le tableau d'octets du préfixe.
- `network` : renvoie l'adresse de base du segment, avec les bits d'hôte remis à zéro.
- `contains` : vérifie si une adresse appartient au préfixe `/64` courant.
- `compose` : combine le préfixe et un identifiant d'interface pour former une adresse IPv6 complète.

### Évitement et dérivation des identifiants réservés

- `is_reserved_iid` : marque les identifiants réservés : l'adresse anycast du routeur de sous-réseau `0`, la passerelle par défaut `1`, les identifiants à bits inférieurs tous à zéro, les plages réservées de la RFC 5453, la plage anycast de sous-réseau de la RFC 2526 et la plage réservée IANA pour EUI-64 Ethernet.
- `derive_iid` : combine un numéro de domaine et un paramètre algébrique pour dériver de manière déterministe un identifiant d'interface non réservé via `ihash::hash64`.
- `iid_from_seed` : mappe de manière déterministe n'importe quelle graine vers un identifiant d'interface non réservé.

### Domaine inversé ip6.arpa.

- `IP6_ARPA_MAX_LEN` : longueur fixe en octets du domaine inversé standard `ip6.arpa.` en minuscules.
- `encode_ip6_arpa` : écrit les demi-octets inversés en minuscules ainsi que le suffixe `.ip6.arpa.` dans un tampon de pile fourni par l'appelant, sans allocation sur le tas.
- `decode_ip6_arpa` : analyse le domaine `ip6.arpa` de manière insensible à la casse, accepte ou non un point final unique, et rejette les caractères invalides, les nombres de demi-octets non standard et les suffixes incorrects.

### Encodage/décodage sans état des noms d'hôte

Utilise le format `v6-<16位小写hex>.<host_label>.v6.<root_base>`.

- `encode_fcrdns` : valide les caractères conformes à la spécification pour les étiquettes et le domaine racine, ainsi que les contraintes de non-vide et de longueur, puis normalise le tout en minuscules pour produire le nom d'hôte.
- `decode_fcrdns` : analyse le nom d'hôte de manière insensible à la casse et accepte un point final unique ; après vérification du domaine racine et des étiquettes, renvoie l'étiquette du nom d'hôte en minuscules ainsi que l'identifiant d'interface.
