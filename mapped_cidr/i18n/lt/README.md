# Dvigubo stekelio adresų tinklo segmentų atitikties tikrinimas

`CidrNet` IPv4 adresus, pritaikytus IPv6, ir natūralius IPv4 adresus lygina tame pačiame adresų šeimos kontekste. Konstravimo metu išvalomos priimančiosios dalies bitės, o atliekant pakartotinius patikrinimus tereikia suvienodinti adresus ir palyginti kaukes. Nei analizė, nei užklausos neatlieka atminties skyrimo.

## Naudojimas

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Su `parse` galima perskaityti tinklo segmentą su prefikso ilgiu, taip pat su `new` perduoti adresą ir prefikso ilgį. Pritaikyto adreso prefikso ilgis, atėmus 96, privalo patekti į IPv4 intervalą, antraip konstravimas nepavyks. `network` ir `prefix` grąžina suvienodintus rezultatus.

`contains` pirmiausia suvienodina tikrinamą adresą, o tada lygina tos pačios šeimos tinklo segmentus. Todėl natūralus IPv6 numatytasis tinklo segmentas taip pat neapima pritaikytų adresų. Protokolų laukus, kuriems būtinas originalios adresų šeimos išsaugojimas, reikia išsaugoti atskirai.
