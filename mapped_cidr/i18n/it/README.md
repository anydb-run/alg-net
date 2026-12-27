# Corrispondenza dei blocchi di rete per gli indirizzi a doppio stack

`CidrNet` colloca gli indirizzi IPv4 mappati in IPv6 e gli indirizzi IPv4 nativi nella stessa famiglia di indirizzi per poterli confrontare. Durante la costruzione vengono azzerati i bit relativi all'host; nelle verifiche successive è sufficiente normalizzare gli indirizzi e confrontare le maschere. Né l'analisi né le query allocano memoria.

## Utilizzo

```rust
use mapped_cidr::CidrNet;

fn main() {
  let net = CidrNet::parse("::ffff:192.0.2.129/120").unwrap();
  assert_eq!(net.prefix(), 24);
  assert!(net.contains("192.0.2.7".parse().unwrap()));
  assert!(!net.contains("192.0.3.7".parse().unwrap()));
}
```

È possibile utilizzare `parse` per leggere un blocco di rete con lunghezza del prefisso, oppure `new` passando un indirizzo e la relativa lunghezza del prefisso. La lunghezza del prefisso dell'indirizzo mappato, sottratta di 96, deve rientrare nell'intervallo consentito per IPv4; in caso contrario, la costruzione fallisce. `network` e `prefix` restituiscono il risultato normalizzato.

`contains` normalizza prima l'indirizzo da verificare, quindi lo confronta con i blocchi di rete della stessa famiglia. Di conseguenza, nemmeno i blocchi di rete predefiniti per IPv6 nativo includono gli indirizzi mappati. I campi del protocollo che richiedono il mantenimento della famiglia di indirizzi originale devono essere salvati separatamente con il loro valore originale.
