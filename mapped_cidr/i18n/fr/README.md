# Correspondance des plages réseau pour les adresses double pile

`CidrNet` place les adresses IPv4 mappées en IPv6 et les adresses IPv4 natives dans la même famille d'adresses pour les comparer. Lors de la construction, les bits d'hôte sont effacés ; lors des vérifications répétées, il suffit de normaliser l'adresse et de comparer le masque. Aucune allocation mémoire n'est effectuée ni lors de l'analyse, ni lors des requêtes.

## Utilisation

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Utilisez `parse` pour lire une plage réseau avec sa longueur de préfixe, ou `new` en passant l'adresse et la longueur du préfixe. La longueur du préfixe de l'adresse mappée moins 96 doit se situer dans la plage IPv4, sinon la construction échoue. `network` et `prefix` renvoient des résultats normalisés.

`contains` normalise d'abord l'adresse à vérifier, puis compare la plage réseau de la même famille. Par conséquent, la plage réseau par défaut des IPv6 natifs n'inclut pas non plus les adresses mappées. Les champs de protocole nécessitant de conserver la famille d'adresses d'origine doivent voir leur valeur initiale sauvegardée séparément.
