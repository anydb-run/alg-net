# drs_kdf

ከውስብስብ ውስብ-አጠናኚና ከቢት መገልበጥ ግራፍ መዋቅር የተገነባ የማህደረ ትውስታ-ከባድ የቃላት ምስጢር ሃሽ ላይብረሪ፤ ሁለት-ልኬት ያለው BlaMka ዙር ፈንክሽንንና ቋሚ ርዝመት ያለው የጨው የባይነሪ ውጤትን ይጠቀማል፣ [fearless_simd](https://crates.io/crates/fearless_simd) በኩልም በብዙ መድረኮች ላይ ደህና የሆነ የቬክተር ማፋጠን ይሰጣል።

## ባህሪያት

- በአንድ ትሬድ የሚሠራና ውጤቱን የሚያረጋግጥ የማህደረ ትውስታ ግራፍ፦ የመጀመሪያው ዙር ሙሉ በሙሉ ከውሂብ ነፃ የሆነ የውስብስብነት-አጠናኪና የቢት መገልበጥ ጠርዞችን ይጠቀማል፤ ይህም በብዙ ተከራዮች የሚካፈል የካሽ ጊዜያዊ ጎን ማጣሪያን ይከላከላል።
- ለልዩ ሃርድዌር የተደረገ ሚዛን-ግጭት፦ የመረጃ ምርጫ በቀጣዩ ዙሮች ውስጥ ከውሂብ ጋር የተያያዘ የማህደረ ትውስታ መዳረሻን ያስገባል፤ ሁሉንም ዙሮች ከውሂብ ነፃ ለማድረግም ምርጫ አለ።
- ቋሚ ርዝመት ያለው የባይነሪ ኮድ፦ ውጤቱ 49 ባይቶችን ይይዛል፤ በቅደም ተከተል የቅጽበት ቁጥር፣ የዘፈቀደ ጨውና የማረጋገጫ ማጠቃለያ ይዟል።
- ዳግም ጥቀምና ራስ-ሰር ማጥራት፦ ጄኔሪክ የመሥራት ቡፈር ይሰጣል፤ ከስኮፕ ሲወጣ ወይም በግልጽ ሲጠራም በየቃሉ ይጠፋል።
- ቋሚ ጊዜ የማረጋገጫ፦ የማይታወቅ የቅጽበት ቁጥር በቀጥታ ይገደባል፤ የማጠቃለያ ምብጨጃም በየባይቱ የኦር ማኅበራዊ ድምር ይጠቀማል።

## የውጤት አደራደር

- አዙሪት 0፦ የቅጽበት ባይቶ፤ በቅጽበት የሚገነባውን የብሎክ ብዛትና የዙር ምርጫ ይወክላል።
- አዙሪት 1 እስከ 17፦ የዘፈቀደ ጨው፤ በኦፕሬቲንግ ሲስተም የሚቀርብ የደህና የዘፈቀደ ምንጭ ይፈጠራል።
- አዙሪት 17 እስከ 49፦ የተገኘ የማረጋገጫ ማጠቃለያ፤ ከ [blake2](https://crates.io/crates/blake2) ተለዋዋጭ ውጤት ሃሽ የተወሰደ ነው።

## የመስፈርት ምርጫዎች

- `VER_V1`፦ የመረጃ ምርጫ፤ 4 MiB ማህደረ ትውስታና ሦስት ዙሮች።
- `VER_V2`፦ ከፍተኛ ስሜት ያለው የሚዲያዊ ምርጫ፤ 16 MiB ማህደረ ትውስታና ሦስት ዙሮች።
- `VER_V1_IMHF`፦ ሁሉንም ዙሮች ከውሂብ ነፃ የሚያደርግ ምርጫ፤ 4 MiB ማህደረ ትውስታና ሦስት ዙሮች።

## የአጠቃቀም ምሳሌ

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // በመረጃ ምርጫና በስርዓት የዘፈቀደ ጨው ሃሽን ያስሉ
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // ሁሉንም ዙሮች ከውሂብ ነፃ ለማድረግ ምርጫን ይጠቀሙ
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // ዳግም ለመጠቀምና በራስ-ሰር ለማጥራት የሚውል የመሥራት ቡፈር በመጠቀም ሃሽና ማረጋገጫን አስፈጽሙ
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

## የመገናኛ ማብራሪያ

- `hash`፦ በመረጃ ምርጫና በዘፈቀደ ጨው ቋሚ ርዝመት ያለውን የቃላት ምስጢር ሃሽ ይፈጥራል።
- `hash_with_ver`፦ የቅጽበት ምርጫን ይወስናልና የዘፈቀደ ጨውን ይፈጥራል።
- `hash_with_ver_salt`፦ የቅጽበት ምርጫንና ውጫዊ የጨው እሴትን ይወስናል፤ ውጤቱም የተወሰነ ነው።
- `hash_with_scratch`፦ ሃሽን ለማስላት የጠራሚው የያዘውን የመሥራት ቡፈር ዳግም ይጠቀማል።
- `verify`፦ የቃላት ምስጢርንና የተኮደውን ሃሽ በቋሚ ጊዜ ይረጋግጣል፤ የማይታወቅ ቅጽበት ከሆነ false ይመልሳል።
- `verify_with_scratch`፦ የቋሚ ጊዜ ማረጋገጫን ለማከናወን የመሥራት ቡፈሩን ዳግም ይጠቀማል፤ ምርጫው ካልተስማማ false ይመልሳል።
- `needs_rehash`፦ የተኮደው ቅጽበት ከዒላማው ምርጫ ጋር ካልተስማማ ወይም የማይታወቅ ቅጽበት ከሆነ true ይመልሳል።
- `Scratch`፦ ጄኔሪክ የማህደረ ትውስታ ማትሪክስ፤ ዳግም መጠቀምንና በግልጽ ማጥራትን ይደግፋል፣ በዲስትራክተር ጊዜም በራስ-ሰር ይጠፋል።
