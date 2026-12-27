# Netwerkgroep-ooreenkoms vir dubbelstapeladresse

`CidrNet` plaas IPv4-adresse wat na IPv6 toegewys is en oorspronklike IPv4-adresse in dieselfde adresfamilie vir vergelyking. Tydens konstruksie word die gasheerbite uitgeskakel; by herhaalde kontroles hoef slegs die adresse genormaliseer en die maskers vergelyk te word. Geen geheue word tydens ontleding of navrae toegewys nie.

## Gebruik

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Gebruik `parse` om 'n netwerkgroep met 'n voorvoegellengte te lees, of `new` om 'n adres en voorvoegellengte oor te dra. Die voorvoegellengte van 'n toegewysde adres minus 96 moet binne die IPv4-omvang val; anders misluk die konstruksie. `network` en `prefix` gee genormaliseerde resultate terug.

`contains` normaliseer eers die adres wat ondersoek moet word en vergelyk dit dan met netwerkgroepe van dieselfde familie. Daarom sluit die versteknetwerkgroep van oorspronklike IPv6 ook nie toegewysde adresse in nie. Protokolvelde wat die oorspronklike adresfamilie moet behou, moet die oorspronklike waardes afsonderlik stoor.
