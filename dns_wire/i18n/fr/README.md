# Encodage et décodage du format de la ligne de message DNS

Bibliothèque d'encodage et de décodage des messages DNS pour les environnements `no_std`, dépendant de `alloc` mais non de `serde` ni des expressions régulières. Prend en charge l'en-tête, la section des questions, les enregistrements de ressources, la compression des noms de domaine, le fractionnement des textes très longs et les trames avec préfixe de longueur TCP, tout en limitant strictement le nombre de sauts et la direction des pointeurs de compression lors du décodage.

## Fonctionnalités

- Prise en charge complète des types `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` et du type inconnu `Raw`
- Le codage des noms de domaine intègre une table de compression à pile de capacité fixe, sans nécessiter de table de hachage sur le tas, et désactive la compression pour les noms de domaine cibles des enregistrements `SRV` conformément à la RFC 2782
- Le décodage des noms de domaine impose que les pointeurs de compression pointent strictement vers l'avant, et rejette les sauts antérieurs, les auto-références, les boucles, les nombres de sauts excessifs, les étiquettes trop longues et les noms complets trop longs
- Les enregistrements `TXT` très longs sont automatiquement encodés en segments de caractères selon la limite maximale, puis reconstitués sans perte lors du décodage, permettant de prendre directement en charge les enregistrements de type clé publique RSA-2048
- `encode_with_limit` annule automatiquement les enregistrements incomplets en cas de dépassement de la limite, définit le drapeau `TC` et met à jour le compteur de chaque segment
- Fournit `reverse_owner_key` pour générer des clés inversées en minuscules et `normalize_name` pour normaliser les noms, facilitant le stockage ordonné des paires clé-valeur et la rétrogradation des préfixes génériques
- Fournit `hinfo_rfc8482` pour la construction assistée et l'encodage/décodage des trames avec préfixe de longueur TCP

## Utilisation

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalisation des noms de domaine et génération de clés inversées
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Construction de l'en-tête du message de réponse
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Encodage automatique en segments des TXT très longs, avec HINFO conforme à la RFC 8482 et OPT EDNS0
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

  // Encodage/décodage et encapsulation dans des trames TCP
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Limitation de la longueur du message et définition automatique du drapeau TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Description des interfaces

### Messages et trames

- `Message::encode` : encode un message DNS complet et renvoie un tableau d'octets
- `Message::encode_with_limit` : encode selon une limite en octets ; en cas de dépassement, annule l'enregistrement courant, définit le drapeau `TC` et tronque les enregistrements suivants
- `Message::decode` : valide la longueur, la sécurité des pointeurs, les limites des enregistrements et les octets en trop, puis décode en `Message`
- `encode_tcp_frame` : ajoute un préfixe de longueur big-endian de deux octets et refuse les messages vides ou trop longs
- `decode_tcp_frame_len` : lit un préfixe de longueur big-endian de deux octets et refuse les préfixes tronqués ou de longueur nulle
- `hinfo_rfc8482` : construit une charge utile d'enregistrement `HINFO` avec `CPU` égal à `RFC8482` et `OS` vide

### Noms de domaine et textes

- `normalize_name` : valide la longueur des étiquettes et du nom complet, supprime un point final unique et convertit en minuscules ASCII ; renvoie une chaîne vide pour le domaine racine
- `reverse_owner_key` : renvoie les octets ASCII minuscules des étiquettes dans l'ordre inverse, séparés et terminés par `\0` ; renvoie un tableau d'octets vide pour le domaine racine
- `encode_txt` : divise un tronçon d'octets de longueur arbitraire en plusieurs segments de caractères avec préfixe de longueur et les écrit dans un tampon ; une entrée vide génère un seul octet nul
- `decode_txt` : lit des segments de caractères consécutifs et les reconstitue sans perte en un tableau d'octets

### Constantes et types

- Constantes du protocole : `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` et les drapeaux d'en-tête `FLAG_*`
- Types énumérés : `QType`, `RCode`, `RData`, `Error`
- Structures : `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
