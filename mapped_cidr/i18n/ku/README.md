# Lihevhatina parçeyên torê yên navnîşanên du-stack

`CidrNet` navnîşanên IPv4 ên ku wekî IPv6 hatine nexşandin û navnîşanên xwerû yên IPv4 di heman malbata navnîşanan de bi hev re berawird dike. Dema avakirinê bitên mêvan tên paqijkirin; di kontrolên dubare de tenê divê navnîşan were standardkirin û maske were berawirdkirin. Di şîrovekirin û lêgerînê de tu bîranîn nayê veqetandin.

## Awayê bikaranînê

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Bi `parse` parçeyên torê yên bi dirêjahiya pêşgir bixwînin; herwiha bi `new` dikarîn navnîşan û dirêjahiya pêşgir derbas bikin. Dirêjahiya pêşgir a navnîşana nexşandî piştî kêmkirina 96 divê di navbera IPv4 de be, wekî ne avakirin têk diçe. `network` û `prefix` encamên standardkirî vedigerînin.

`contains` pêşî navnîşana lêgerrînê standard dike, paşê parçeya torê ya heman malbatê berawird dike. Ji ber vê yekê parçeya torê ya xwerû ya IPv6 jî bi awayekî bingehîn navnîşana nexşandî nahewîne. Ji bo qadên protokolan ên ku divê malbata navnîşanên orîjînal biparêzin, divê nirxên orîjînal bi awayekî cuda bên hilanîn.
