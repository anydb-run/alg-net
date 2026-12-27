# drs_kdf

混合深度ロバスト性とビット反転グラフ構造に基づくメモリハードなパスワードハッシュライブラリ。2次元BlaMkaラウンド関数と固定長のソルト付きバイナリ出力を採用し、[fearless_simd](https://crates.io/crates/fearless_simd) によりクロスプラットフォームの安全なベクトル演算アクセラレーションを提供する。

## 特性

- シングルスレッドの決定論的メモリグラフ：最初のラウンドでは純粋にデータ非依存の深度ロバスト性とビット反転グラフのエッジを使用し、マルチテナントの共有キャッシュにおけるタイミングサイドチャネルを回避する。
- 専用ハードウェアへの耐性を考慮したトレードオフ：デフォルトの混合モードでは後続ラウンドにデータ依存のメモリアクセスを導入し、全ラウンドをデータ非依存モードに設定することも可能。
- 固定長のバイナリエンコーディング：出力は常に49バイトで、バージョン番号、ランダムソルト、チェックサムが順に格納される。
- 再利用と自動クリア：ジェネリックなワークスペースバッファを提供し、スコープ外へ退去時または明示的な呼び出し時に1バイト単位で揮発性クリアを行う。
- 定時検証：未知のバージョン番号は即座に拒否し、チェックサムの比較にはバイトごとのXOR累積方式を採用する。

## 出力レイアウト

- オフセット 0：バージョンバイト。コンパイル時のブロック数とラウンドモードをマッピングする。
- オフセット 1〜17：ランダムソルト。OSの安全な乱数生成器から生成される。
- オフセット 17〜49：派生チェックサム。[blake2](https://crates.io/crates/blake2) の可変出力ハッシュから抽出される。

## パラメータモード

- `VER_V1`：デフォルトの混合モード。メモリ 4 MiB、3ラウンドの反復。
- `VER_V2`：高感度混合モード。メモリ 16 MiB、3ラウンドの反復。
- `VER_V1_IMHF`：全ラウンドデータ非依存モード。メモリ 4 MiB、3ラウンドの反復。

## 使用例

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // デフォルトモードとシステムのランダムソルトを使用してハッシュを計算
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // 全ラウンドデータ非依存モードを使用
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // 自動クリア付きワークスペースバッファを再利用してハッシュと検証を実行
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

## インターフェース説明

- `hash`：デフォルトモードとランダムソルトを使用して固定長のパスワードハッシュを生成する。
- `hash_with_ver`：バージョンモードを指定しランダムソルトを生成する。
- `hash_with_ver_salt`：バージョンモードと外部ソルト値を指定し、決定論的な結果を出力する。
- `hash_with_scratch`：呼び出し元が保持するワークスペースバッファを再利用してハッシュを計算する。
- `verify`：定時でパスワードとエンコードされたハッシュを検証する。未知のバージョンの場合は偽を返す。
- `verify_with_scratch`：ワークスペースバッファを再利用して定時検証を実行する。モード不一致の場合は偽を返す。
- `needs_rehash`：エンコードされたバージョンが目標モードと一致しない場合、または未知のバージョンの場合に真を返す。
- `Scratch`：ジェネリックなメモリ行列。再利用、明示的なクリア、およびデストラクタ実行時の自動クリアに対応。
