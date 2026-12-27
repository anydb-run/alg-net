# IPv6 /64 접두사 풀 및 상태 없는 역방향 도메인 인코딩/디코딩

`v6pool`은 IPv6 `/64` 접두사 값 타입, 유보 인터페이스 식별자 회피 및 결정론적 파생, `ip6.arpa.` 할당 없는 양방향 인코딩/디코딩, 그리고 상태 없는 순방향 확인 역방향 DNS 호스트명 인코딩/디코딩을 제공합니다.

`std`가 기본적으로 비활성화되어 있어도 `no_std`에 `alloc`을 추가한 환경에서 사용할 수 있습니다. 핵심 인코딩/디코딩은 정규식 및 직렬화 프레임워크에 의존하지 않으며, 해시는 모두 [ihash](https://atomgit.com/anydb/alg-hash/blob/main/ihash/README.md)를 통일적으로 사용합니다.

## 사용

```rust
use core::net::Ipv6Addr;

use v6pool::{
  IP6_ARPA_MAX_LEN, Prefix64, decode_fcrdns, decode_ip6_arpa, derive_iid, encode_fcrdns,
  encode_ip6_arpa, iid_from_seed, is_reserved_iid,
};

fn main() -> v6pool::Result<()> {
  // 주소로부터 /64 접두사를 생성하고 호스트 비트를 0으로 설정합니다.
  let prefix = Prefix64::from_ipv6("2001:db8:1:2::99".parse().expect("유효한 IPv6 주소"));
  assert_eq!(
    prefix.network(),
    "2001:db8:1:2::".parse::<Ipv6Addr>().expect("유효한 네트워크 구간")
  );

  // 결정론적으로 비유보 인터페이스 식별자를 파생합니다.
  let iid = derive_iid(42, 1);
  assert!(!is_reserved_iid(iid));
  assert_eq!(iid, derive_iid(42, 1));
  assert!(!is_reserved_iid(iid_from_seed(0)));

  let addr = prefix.compose(iid);
  assert!(prefix.contains(addr));

  // 스택 버퍼에서 ip6.arpa. 양방향 인코딩/디코딩을 실행합니다.
  let mut buf = [0u8; IP6_ARPA_MAX_LEN];
  let arpa = encode_ip6_arpa(addr, &mut buf);
  assert_eq!(arpa.len(), IP6_ARPA_MAX_LEN);
  assert_eq!(decode_ip6_arpa(arpa), Some(addr));

  // 상태 없는 순방향 및 역방향 호스트명을 양방향으로 변환합니다.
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

## 인터페이스 설명

### Prefix64

빅 엔디안 순서의 네트워크 접두사 바이트를 저장하며, 생성, 포함 여부 판단 및 주소 결합을 지원합니다.

- `from_octets`：빅 엔디안 순서 바이트 배열로부터 `/64` 접두사를 생성합니다.
- `from_ipv6`：주소의 상위 64비트를 잘라내고 호스트 비트를 마스킹합니다.
- `octets`：접두사 바이트 배열을 반환합니다.
- `network`：호스트 비트가 0으로 설정된 네트워크 구간 기본 주소를 반환합니다.
- `contains`：주소가 현재 `/64` 접두사에 속하는지 판단합니다.
- `compose`：접두사와 인터페이스 식별자를 결합하여 전체 IPv6 주소를 생성합니다.

### 유보 식별자 회피 및 파생

- `is_reserved_iid`：서브넷 라우터 애니캐스트 `0`, 기본 게이트웨이 `1`, 하위 비트 전체 0, RFC 5453 유보 구간, RFC 2526 서브넷 애니캐스트 구간 및 IANA 이더넷 EUI-64 유보 구간을 표시합니다.
- `derive_iid`：도메인 번호와 대수를 결합하여 `ihash::hash64`를 통해 결정론적으로 비유보 인터페이스 식별자를 파생합니다.
- `iid_from_seed`：임의의 시드를 결정론적으로 비유보 인터페이스 식별자로 매핑합니다.

### ip6.arpa. 역방향 도메인

- `IP6_ARPA_MAX_LEN`：표준 소문자 `ip6.arpa.` 역방향 도메인의 고정 바이트 길이입니다.
- `encode_ip6_arpa`：호출자가 제공한 스택 버퍼에 소문자 역순 반바이트 및 `.ip6.arpa.` 접미사를 기록하며, 힙 할당이 없습니다.
- `decode_ip6_arpa`：대소문자를 구분하지 않고 `ip6.arpa` 도메인을 파싱하며, 끝에 마침표가 있거나 없는 경우를 모두 허용합니다. 불법 문자, 비표준 반바이트 수 및 잘못된 접미사는 거부합니다.

### 상태 없는 호스트명 인코딩/디코딩

`v6-<16자리 소문자 hex>.<host_label>.v6.<root_base>` 형식을 사용합니다.

- `encode_fcrdns`：레이블과 루트 도메인의 도메인 규격 문자, 비공백 및 길이 제약을 검증하고, 소문자로 정규화한 후 호스트명을 출력합니다.
- `decode_fcrdns`：대소문자를 구분하지 않고 호스트명을 파싱하며 끝에 마침표 하나가 있는 경우를 허용합니다. 루트 도메인과 레이블을 검증한 후 소문자 호스트 레이블과 인터페이스 식별자를 반환합니다.
