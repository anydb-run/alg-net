# drs_kdf

Bibliothèque de hachage de mots de passe à difficulté mémoire, fondée sur une structure de graphe hybride en profondeur robuste et en inversion de bits, utilisant une fonction de ronde BlaMka bidimensionnelle et une sortie binaire de longueur fixe avec sel, tout en bénéficiant d'une accélération vectorielle sécurisée et multiplateforme via [fearless_simd](https://crates.io/crates/fearless_simd).

## Fonctionnalités

- Graphe mémoire déterministe monothread : la première ronde emploie des arêtes de graphe robustes en profondeur et en inversion de bits, entièrement indépendantes des données, afin d'éviter les canaux latents temporels liés au partage de cache entre plusieurs locataires.
- Compromis contre le matériel dédié : le mode hybride par défaut introduit des accès mémoire dépendants des données dans les rondes suivantes, avec une option pour un mode entièrement indépendant des données sur toutes les rondes.
- Encodage binaire de longueur fixe : sortie fixe de 49 octets, comprenant successivement le numéro de version, un sel aléatoire et un résumé de vérification.
- Réutilisation et effacement automatique : fournit un tampon de travail générique, dont chaque mot est effacé de manière volatile à la sortie de la portée ou lors d'un appel explicite.
- Vérification en temps constant : les numéros de version inconnus sont directement rejetés, et la comparaison du résumé s'effectue par accumulation d'OU exclusif octet par octet.

## Disposition de la sortie

- Décalage 0 : octet de version, mappant le nombre de blocs à la compilation et le mode de ronde.
- Décalage 1 à 17 : sel aléatoire, généré par une source de hasard sécurisée du système d'exploitation.
- Décalage 17 à 49 : résumé de vérification dérivé, extrait à l'aide du hachage à sortie variable de [blake2](https://crates.io/crates/blake2).

## Modes de paramétrage

- `VER_V1` : mode hybride par défaut, mémoire de 4 MiB, trois rondes d'itération.
- `VER_V2` : mode hybride à haute sensibilité, mémoire de 16 MiB, trois rondes d'itération.
- `VER_V1_IMHF` : mode entièrement indépendant des données sur toutes les rondes, mémoire de 4 MiB, trois rondes d'itération.

## Exemples d'utilisation

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Calculer le hachage avec le mode par défaut et un sel aléatoire du système
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Utiliser le mode entièrement indépendant des données sur toutes les rondes
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Réutiliser le tampon de travail à effacement automatique pour effectuer le hachage et la vérification
  let salt = [7u8; SALT_LEN];
  let mut scratch = Scratch::<4096>::new();
  let reused = hash_with_scratch(password, VER_V1, salt, &mut scratch)?;
  assert!(verify_with_scratch(password, &reused, &mut scratch));
  scratch.zeroize();

  println!(
    "ver={} len={} verify={} rehash_to_v2={}",
    encoded[0],
    encoded.len(),
    verify(password, &encoded),
    needs_rehash(&encoded, VER_V2),
  );
  Ok(())
}
```

## Description des interfaces

- `hash` : génère un hachage de mot de passe de longueur fixe en utilisant le mode par défaut et un sel aléatoire.
- `hash_with_ver` : génère un hachage en spécifiant le mode de version et un sel aléatoire.
- `hash_with_ver_salt` : génère un résultat déterministe en spécifiant le mode de version ainsi qu'un sel externe.
- `hash_with_scratch` : calcule le hachage en réutilisant le tampon de travail fourni par l'appelant.
- `verify` : vérifie en temps constant le mot de passe et le hachage encodé ; renvoie faux pour les versions inconnues.
- `verify_with_scratch` : exécute la vérification en temps constant en réutilisant le tampon de travail ; renvoie faux si les modes ne correspondent pas.
- `needs_rehash` : renvoie vrai lorsque la version encodée ne correspond pas au mode cible ou qu'il s'agit d'une version inconnue.
- `Scratch` : matrice mémoire générique prenant en charge la réutilisation, l'effacement explicite et l'effacement automatique lors de la destruction.
