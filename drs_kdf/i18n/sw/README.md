# drs_kdf

Maktaba ya uhashi wa maneno ya siri yenye ugumu wa kumbukumbu, inayojengwa kwenye muundo wa mchoro mseto wa uimara wa kina na kugeuza biti, ikiwa na fankisheni ya mzunguko wa BlaMka ya pande mbili na toleo lenye urefu thabiti linalojumuisha chumvi kwenye binary, na kutoa kasi ya vekta salama katika majukwaa mbalimbali kupitia [fearless_simd](https://crates.io/crates/fearless_simd).

## Sifa

- Mchoro wa kumbukumbu thabiti wa utendaji mmoja: mzunguko wa kwanza hutumia kingo za mchoro wa uimara wa kina na kugeuza biti zisizotegemea data kabisa, ili kuepuka njia za pembeni za muda zinazotokana na kashari inayoshirikiwa na watumiaji kadhaa.
- Ulinganishaji dhidi ya vifaa maalumu: kiwango cha mseto cha chaguo-msingi huingiza upatikanaji wa kumbukumbu unaotegemea data katika mizunguko inayofuata, huku kiwango cha chaguo la mizunguko yote isiyo tegemea data kabisa likiapatikana.
- Ukodishaji wa binary wenye urefu thabiti: toleo lina urefu thabiti wa baiti 49, kwa mpangilio wa nambari ya toleo, chumvi nasibu na muhtasari wa uthibitishaji.
- Kutumia tena na kufuta kiotomatiki: hutoa kasha ya kazi ya jumla ambayo hufutwa neno kwa neno inapotoka katika eneo la utendaji au inapoitwa waziwazi.
- Uthibitishaji wa muda thabiti: nambari ya toleo isiyojulikana hukataliwa moja kwa moja, na ulinganishaji wa muhtasari hutumia mchanganyiko wa XOR baiti kwa baiti.

## Mpangilio wa toleo

- Ofsenti 0: baiti ya toleo, inayohusianisha idadi ya vizuizi vya wakati wa uundaji na kiwango cha mizunguko.
- Ofsenti 1 hadi 17: chumvi nasibu, inayozalishwa na chanzo cha nasibu cha usalama cha mfumo wa matumizi.
- Ofsenti 17 hadi 49: muhtasari wa uthibitishaji uliotokana, unaochotwa kutoka kwa uhashi wenye toleo linalobadilika wa [blake2](https://crates.io/crates/blake2).

## Viwango vya parameta

- `VER_V1`: kiwango cha mseto cha chaguo-msingi, MiB 4 za kumbukumbu, mizunguko mitatu.
- `VER_V2`: kiwango cha mseto chenye unyeti mkubwa, MiB 16 za kumbukumbu, mizunguko mitatu.
- `VER_V1_IMHF`: kiwango cha mizunguko yote isiyo tegemea data kabisa, MiB 4 za kumbukumbu, mizunguko mitatu.

## Mfano wa matumizi

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Hesabu uhashi kwa kutumia kiwango cha chaguo-msingi na chumvi nasibu ya mfumo
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Tumia kiwango cha mizunguko yote isiyo tegemea data kabisa
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Tumia tena kasha ya kazi inayofutwa kiotomatiki ili kutenda uhashi na uthibitishaji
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

## Maelezo ya kiolesura

- `hash`: chanya uhashi wa neno la siri wenye urefu thabiti kwa kutumia kiwango cha chaguo-msingi na chumvi nasibu.
- `hash_with_ver`: chagua kiwango cha toleo na uzalishie chumvi nasibu.
- `hash_with_ver_salt`: chagua kiwango cha toleo na thamani ya chumvi ya nje, kisha utoe matokeo thabiti.
- `hash_with_scratch`: tumia tena kasha ya kazi inayomilikiwa na mwaitaji ili kuhesabu uhashi.
- `verify`: fanya uthibitishaji wa muda thabiti wa neno la siri dhidi ya uhashi uliokodishwa; toleo lisilojulikana linarudisha false.
- `verify_with_scratch`: tumia tena kasha ya kazi ili kufanya uthibitishaji wa muda thabiti; kiwango kisicholingana kinarudisha false.
- `needs_rehash`: inarudisha true ikiwa toleo lililokodishwa halilingani na kiwango kinachohitajika au likiwa toleo lisilojulikana.
- `Scratch`: matriki ya kumbukumbu ya jumla inayounga mkono kutumika tena, kufutwa waziwazi na kufutwa kiotomatiki inapoharibiwa.
