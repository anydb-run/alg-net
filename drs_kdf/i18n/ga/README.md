# drs_kdf

Leabharlann haschaí focal faire atá casta ó thaobh cuimhne, bunaithe ar struchtúr graif measctha atá buan i gcoinne doimhneachta agus a mhalartóidh bití, a úsáideann fheidhm rothair dhéthoiseach BlaMka agus aschur déthaobhach fadseasta le salann, agus a sholáthraíonn luasghéarú veicteora sábháilte ilardáin trí [fearless_simd](https://crates.io/crates/fearless_simd).

## Gnéithe

- Gráf cuimhne cinntitheach aon-theannta: úsáideann an chéad rothair imill graif nach mbraitheann ar shonraí atá buan i gcoinne doimhneachta agus a mhalartóidh bití, chun bealaí fo-thrácht ama a bhaineann le taisc comhroinnte ilfhostaithe a sheachaint.
- Comhrac i gcoinne chothromaíochtaí crua-earraí speisialta: tugann an socrú measctha réamhshocraithe rochtain ar chuíomha a bhraitheann ar shonraí isteach sna rothair ina dhiaidh sin; tá rogha ann socrú nach mbraitheann ar shonraí sna rothair uile a úsáid.
- Chódú déthaobhach fadseasta: aschur 49 bait i gcónaí, is iad an leagan, an salann randamach agus an achoimre fíoraithe iad faoi seach.
- Athúsáid agus glanadh uathoibríoch: soláthraítear bufer foirceann ginearálaithe, agus glantar gach bait go díleáite nuair a fhoirclítear an raon nó nuair a thugtar glanadh follasach.
- Fíorú am-chomhionann: diúltaítear láithreach do leagan neamh-aithnithe; déantar an achoimre a chur le chéile trí XOR bait ar bhait.

## Leagan amach an aschuir

- Imeall 0: bait leagain, a mhapálann líon na mblocanna ag an am compaictála agus an socrú rothair.
- Imeall 1 go 17: salann randamach, a ghintear le foinse randamach shábháilte an chórais oibriúcháin.
- Imeall 17 go 49: achoimre fíoraithe dhíorthaithe, a bhaintear trí thochailt haschaí aschur-athraitheach bunaithe ar [blake2](https://crates.io/crates/blake2).

## Socruithe paraiméadair

- `VER_V1`: an socrú measctha réamhshocraithe, 4 MiB cuimhne, trí rothair.
- `VER_V2`: socrú measctha ard-íogair, 16 MiB cuimhne, trí rothair.
- `VER_V1_IMHF`: socrú nach mbraitheann ar shonraí sna rothair uile, 4 MiB cuimhne, trí rothair.

## Léirithe úsáide

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // Ríomh haschaí leis an socrú réamhshocraithe agus le salann randamach an chórais
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // Socrú nach mbraitheann ar shonraí sna rothair uile a úsáid
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // Athúsáid bufer foirceann a ghlantar go huathoibríoch chun an haschaí agus an fíorú a dhéanamh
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

## Míniú ar an gcomhéadan

- `hash`: haschaí focal faire fadseasta a ghiniúint leis an socrú réamhshocraithe agus le salann randamach.
- `hash_with_ver`: leagan agus socrú a shonrú agus salann randamach a ghiniúint.
- `hash_with_ver_salt`: leagan agus socrú a shonrú, chomh maith le salann seachtrach, chun toradh cinntitheach a thabhairt.
- `hash_with_scratch`: haschaí a ríomh trí bhuffer foirceann an glaoiteora a athúsáid.
- `verify`: focal faire agus an haschaí códaithe a fhíorú in am chomhionann; tarraingítear bréag nuair nach aithnítear an leagan.
- `verify_with_scratch`: fíorú am-chomhionann a dhéanamh trí bhuffer foirceann a athúsáid; tarraingítear bréag mura n-oireann an socrú.
- `needs_rehash`: tarraingítear fíor nuair nach n-oireann leagan an chóid an socrú sprioc, nó nuair nach aithnítear an leagan.
- `Scratch`: maitrís cuimhne ginearálaithe a thacaíonn le hathúsáid, glanadh follasach agus glanadh uathoibríoch ag an deireadh.
