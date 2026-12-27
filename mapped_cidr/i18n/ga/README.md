# Meaitseáil réimsí líonra le seoltaí dhá stac

`CidrNet` chuireann seoltaí IPv4 atá mapáilte go IPv6 agus seoltaí dúchasacha IPv4 i bhfíonra chéanna chun comparáid a dhéanamh. Ag tógáil, scriostar na bití óstáin; agus athsheiceáil á dhéanamh, ní gá ach an seoladh a chaighdeánú agus an masc a chur i gcomparáid. Ní dhéantar cuimhne a leithdháileadh ná le linn an pharsála ná le linn na d'fhiosrúchán.

## Úsáid

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

Úsáidtear `parse` chun réimse líonra a bhfuil fad réimse aige a léamh; is féidir `new` a úsáid freisin chun seoladh agus fad réimse a sheoladh isteach. Tar éis 96 a tharraingt de fhad réimse an tseolta mhapáilte, ní mór an toradh a bheith laistigh de raon IPv4; murach sin, teipfidh an tógáil. Tugann `network` agus `prefix` an toradh caighdeánaithe ar ais.

`contains` caighdeánaíonn sé an seoladh atá le scrúdú ar dtús, agus ansin cuireann sé i gcomparáid é le réimse líonra den fhíonra chéanna. Dá bhrí sin, ní chuimsíonn réimse líonra réamhshocraithe IPv6 dúchasach seoltaí mapáilte ach oiread. Ba cheart na réimseacha prótacail a chaithfidh an fhíonra bunaidh a choinneáil a shábháil ar leithligh lena luachanna bunaidh.
