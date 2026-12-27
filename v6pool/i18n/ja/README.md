# IPv6 /64 プレフィックスプールとステートレス逆引きドメイン名のエンコード/デコード

`v6pool` は、IPv6 `/64` プレフィックス値型、予約インターフェース識別子の回避と決定論的派生、`ip6.arpa.` ゼロ割り当て双方向エンコード/デコード、およびステートレスな順方向確認型逆引き DNS ホスト名エンコード/デコードを提供します。

`std` がデフォルトで無効の場合でも、`no_std` に `alloc` を追加した環境で使用できます。コアのエンコード/デコードは正規表現やシリアライズフレームワークに依存せず、ハッシュはすべて [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md) を一貫して使用します。

## 使用方法

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // アドレスから /64 プレフィックスを構築し、ホストビットをクリアします。
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("有効な IPv6 アドレス"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("有効なネットワークセグメント")
  );

  // 予約されていないインターフェース識別子を決定論的に派生します。
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // スタックバッファ上で ip6.arpa. の双方向エンコード/デコードを実行します。
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // ステートレスな順方向および逆方向のホスト名の双方向変換。
  let fqdn = encode_fcrdns(iid, "mx1", "example.com")?;
  assert_eq!(
    decode_fcrdns(&fqdn, "example.com"),
    Some(("mx1".into(), iid))
  );

  println!("addr={addr}");
  println!("arpa={arpa}");
  println!("fqdn={fqdn}");
  Ok(())
}
```

## インターフェース説明

### Prefix64

ビッグエンディアン形式のネットワークプレフィックスバイトを保存し、構築、包含判定、アドレスの結合をサポートします。

- `from_octets`：ビッグエンディアン形式のバイト配列から `/64` プレフィックスを構築します。
- `from_ipv6`：アドレスの上位 64 ビットを切り出し、ホストビットをマスクします。
- `octets`：プレフィックスのバイト配列を返します。
- `network`：ホストビットがゼロにリセットされたネットワークベースアドレスを返します。
- `contains`：アドレスが現在の `/64` プレフィックスに属するかどうかを判定します。
- `compose`：プレフィックスとインターフェース識別子を結合して完全な IPv6 アドレスを生成します。

### 予約識別子の回避と派生

- `is_reserved_iid`：サブネットルーターのアニーキャスト `0`、デフォルトゲートウェイ `1`、下位ビットがすべてゼロ、RFC 5453 で予約されたセグメント、RFC 2526 のサブネットアニーキャストセグメント、および IANA イーサネット EUI-64 予約セグメントをマークします。
- `derive_iid`：ドメイン名番号と代数を組み合わせて、`ihash::hash64` 経由で予約されていないインターフェース識別子を決定論的に派生します。
- `iid_from_seed`：任意のシードを予約されていないインターフェース識別子に決定論的にマッピングします。

### ip6.arpa. 逆引きドメイン名

- `IP6_ARPA_MAX_LEN`：標準的な小文字の `ip6.arpa.` 逆引きドメイン名の固定バイト長です。
- `encode_ip6_arpa`：呼び出し元が提供したスタックバッファに、小文字の逆順半バイトと `.ip6.arpa.` 接尾辞を書き込みます。ヒープ割り当ては行いません。
- `decode_ip6_arpa`：`ip6.arpa` ドメイン名を大文字小文字を区別せずに解析します。末尾のドットが1つあってもなくても構わず、不正な文字、非標準的な半バイト数、および誤った接尾辞は拒否します。

### ステートレスなホスト名のエンコード/デコード

`v6-<16桁の小文字16進数>.<host_label>.v6.<root_base>` 形式を採用します。

- `encode_fcrdns`：ラベルとルートドメイン名のドメイン名仕様に準拠した文字、非空性、および長さの制約を検証し、小文字に正規化した後、ホスト名を出力します。
- `decode_fcrdns`：ホスト名を大文字小文字を区別せずに解析し、末尾のドットが1つあっても構いません。ルートドメイン名とラベルを検証した後、小文字のホストラベルとインターフェース識別子を返します。
