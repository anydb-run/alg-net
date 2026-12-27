# DNS trådformat – koding og dekoding

Kodings- og dekodingsbibliotek for DNS-pakker i `no_std`-miljøer. Avhenger av `alloc`, men ikke av `serde` eller regulære uttrykk. Dekker meldingshoder, spørsmålsseksjoner, ressursposter, domenekompresjon, oppdeling av svært lange tekster og TCP-rammer med lengdeprefiks. Under dekoding begrenses antallet hopp for kompresjonspesere og retning strengt.

## Funksjoner

- Full støtte for `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` og den ukjente typen `Raw`
- Domenekodingen innebygger et kompresjonsbord med fast stabelkapasitet, uten behov for en hashtabell på heapen. I samsvar med RFC 2782 deaktiveres kompresjon for mål Domenenavn i `SRV`-poster
- Domenedekoding krever at kompresjonspesere strengt peker fremover. Forhåndshopp, selvreferanser, løkker, for mange hopp, for lange etiketter og for lange fullstendige navn avvises
- Veldig lange `TXT`-poster deles automatisk opp i segmenter etter tegngrensen under koding, og settes tapfritt sammen igjen under dekoding. Dette støtter direkte poster med RSA-2048-publikumnøkler
- `encode_with_limit` ruller automatisk tilbake ufullstendige poster når bytegrensen overskrides, setter `TC`-flagget og oppdaterer tellerne for hver seksjon
- Tilbyr `reverse_owner_key` for omvendt småskrevet nøkkel og `normalize_name` for normalisering, noe som letter for ordnet nøkkel-verdi-lagring og tilbakeslag for jokertegnprefikser
- Tilbyr `hinfo_rfc8482` som hjelpefunksjon for konstruksjon, samt koding og dekoding av TCP-rammer med lengdeprefiks

## Bruk

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // Normalisering av domenenavn og generering av omvendt nøkkel
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // Konstruering av meldingshode for svar
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // Automatisk oppdeling og koding av svært lange TXT-poster, inkludert RFC 8482 HINFO og EDNS0 OPT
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

  // Koding, dekoding og innpakning i TCP-rammer
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // Begrensning av pakkelengde og automatisk setting av TC
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## Grensesnittsdokumentasjon

### Pakker og rammer

- `Message::encode`: Koder en komplett DNS-pakke og returnerer en bytearray
- `Message::encode_with_limit`: Koder innenfor en angitt bytegrense. Ved overskridelse rulles den aktuelle posten tilbake, `TC` settes og etterfølgende poster kuttes
- `Message::decode`: Dekoder til en `Message` etter å ha kontrollert lengde, sikkerhet for kompresjonspesere, grenser for poster i hver seksjon og eventuelle etterfølgende bytes
- `encode_tcp_frame`: Legger til en tobytes stor-endiansk lengdeprefiks og avviser tomme pakker og pakker som er for lange
- `decode_tcp_frame_len`: Leser en tobytes stor-endiansk lengdeprefiks og avviser avbrutte prefikser og null lengde
- `hinfo_rfc8482`: Konstruerer nyttelasten til en `HINFO`-post med `CPU` satt til `RFC8482` og `OS` som tom streng

### Domenenavn og tekst

- `normalize_name`: Kontrollerer lengden på etiketter og fullstendige navn, fjerner ett eventuelt avsluttende punkt og konverterer til ASCII med små bokstaver. Rotdomenet returneres som en tom streng
- `reverse_owner_key`: Skriver ut ASCII med små bokstaver for etikettene i omvendt rekkefølge, skilt med `\0` og avsluttet med `\0`. Rotdomenet returneres som en tom bytearray
- `encode_txt`: Deler et byteutsnitt av vilkårlig lengde opp i flere tegnsegmenter med lengdeprefiks og skriver dem til en buffer. Tom inndata skrives som én enkelt nullbyte
- `decode_txt`: Leser sammenhengende tegnsegmenter og setter dem tapfritt sammen til en bytearray

### Konstanter og typer

- Protokollkonstanter: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` og flaggene i meldingshodet `FLAG_*`
- Enumerasjonstyper: `QType`, `RCode`, `RData` og `Error`
- Strukturer: `Header`, `Question`, `ResourceRecord`, `EdnsOpt` og `Message`
