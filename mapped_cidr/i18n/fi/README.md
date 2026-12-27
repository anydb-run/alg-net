# Kahden pinon osoitteiden aliverkon vastaavuus

`CidrNet` asettaa IPv6:ksi kartoitetut IPv4-osoitteet ja alkuperäiset IPv4-osoitteet samaan osoiteperheeseen vertailua varten. Osoitteen isäntäosat nollataan rakentamisen yhteydessä, ja toistuvissa tarkistuksissa riittää normalisoida osoite ja verrata maskia. Tulkinnassa ja kyselyissä ei varata muistia.

## Käyttö

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

`parse` lukee aliverkon etuliitteen pituuden kanssa, ja `new` voi vastaanottaa osoitteen sekä etuliitteen pituuden. Kartoitetun osoitteen etuliitteen pituuden ja 96:n erotuksen on oltava IPv4:n sallimalla alueella, muuten rakentaminen epäonnistuu. `network` ja `prefix` palauttavat normalisoidut tulokset.

`contains` normalisoi ensin tarkistettavan osoitteen ja vertaa sitä sitten samaan perheeseen kuuluvaa aliverkkoa vastaan. Siksi alkuperäisen IPv6-osoitteen oletusaliverkko ei myöskään sisällä kartoitettuja osoitteita. Alkuperäisen osoiteperheen protokollakentät, jotka on säilytettävä, on tallennettava erikseen.
