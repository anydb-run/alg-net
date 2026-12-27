# drs_kdf

혼합 깊이 강건성 및 비트 반전 그래프 구조를 기반으로 한 메모리 하딩 비밀번호 해시 라이브러리입니다. 2차원 BlaMka 라운드 함수와 고정 길이의 솔트 처리된 바이너리 출력을 사용하며, [fearless_simd](https://crates.io/crates/fearless_simd)를 통해 크로스 플랫폼 안전 벡터 가속을 제공합니다.

## 기능

- 단일 스레드 결정론적 메모리 그래프: 첫 라운드에서는 순수하게 데이터와 무관한 깊이 강건성 및 비트 반전 그래프 에지를 사용하여 멀티 테넌트 공유 캐시의 타이밍 채널 공격을 방지합니다.
- 전용 하드웨어에 대한 저항성 균형: 기본 혼합 모드는 후속 라운드에서 데이터 의존적 메모리 접근을 도입하며, 모든 라운드에서 데이터와 무관한 모드를 선택적으로 사용할 수 있습니다.
- 고정 길이 바이너리 인코딩: 버전 번호, 랜덤 솔트, 검증 요약 순으로 49바이트의 고정 출력을 생성합니다.
- 재사용 및 자동 초기화: 범용 작업 영역 버퍼를 제공하며, 스코프 종료 시 또는 명시적 호출 시 워드 단위로 소멸성 제로화를 수행합니다.
- 상수 시간 검증: 알 수 없는 버전 번호는 즉시 거부하며, 요약 비교는 바이트 단위 XOR 누적 방식을 사용합니다.

## 출력 레이아웃

- 오프셋 0: 버전 바이트. 컴파일 시 블록 수와 라운드 모드를 매핑합니다.
- 오프셋 1~17: 랜덤 솔트. 운영 체제의 보안 랜덤 소스에서 생성합니다.
- 오프셋 17~49: 파생 검증 요약. [blake2](https://crates.io/crates/blake2)의 가변 출력 해시를 기반으로 추출합니다.

## 파라미터 모드

- `VER_V1`: 기본 혼합 모드, 4 MiB 메모리, 3회 반복.
- `VER_V2`: 고민감도 혼합 모드, 16 MiB 메모리, 3회 반복.
- `VER_V1_IMHF`: 모든 라운드에서 데이터와 무관한 모드, 4 MiB 메모리, 3회 반복.

## 사용 예시

```rust
use drs_kdf::{
  Result, SALT_LEN, Scratch, VER_V1, VER_V1_IMHF, VER_V2, hash, hash_with_scratch, hash_with_ver,
  needs_rehash, verify, verify_with_scratch,
};

fn main() -> Result<()> {
  let password = b"correct horse battery staple";

  // 기본 모드와 시스템 랜덤 솔트를 사용하여 해시 계산
  let encoded = hash(password)?;
  assert!(verify(password, &encoded));
  assert!(!verify(b"wrong password", &encoded));
  assert!(!needs_rehash(&encoded, VER_V1));
  assert!(needs_rehash(&encoded, VER_V2));

  // 모든 라운드에서 데이터와 무관한 모드 사용
  let imhf = hash_with_ver(password, VER_V1_IMHF)?;
  assert!(verify(password, &imhf));

  // 재사용 및 자동 초기화되는 작업 영역 버퍼로 해시 및 검증 실행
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

## 인터페이스 설명

- `hash`: 기본 모드와 랜덤 솔트를 사용하여 고정 길이의 비밀번호 해시를 생성합니다.
- `hash_with_ver`: 버전 모드를 지정하고 랜덤 솔트를 생성합니다.
- `hash_with_ver_salt`: 버전 모드와 외부 솔트 값을 지정하여 결정론적 결과를 출력합니다.
- `hash_with_scratch`: 호출자가 보유한 작업 영역 버퍼를 재사용하여 해시를 계산합니다.
- `verify`: 상수 시간 방식으로 비밀번호와 인코딩된 해시를 검증하며, 알 수 없는 버전은 false를 반환합니다.
- `verify_with_scratch`: 작업 영역 버퍼를 재사용하여 상수 시간 검증을 실행하며, 모드 불일치 시 false를 반환합니다.
- `needs_rehash`: 인코딩된 버전이 목표 모드와 일치하지 않거나 알 수 없는 버전일 경우 true를 반환합니다.
- `Scratch`: 범용 메모리 행렬로, 재사용 및 명시적 초기화를 지원하며 소멸 시 자동으로 초기화됩니다.
