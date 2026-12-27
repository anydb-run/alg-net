# DNS 패킷 라인 포맷 인코딩/디코딩

`no_std` 환경용 DNS 패킷 인코딩/디코딩 라이브러리로, `alloc`에 의존하며 `serde`와 정규 표현식에는 의존하지 않습니다. 메시지 헤더, 질문 섹션, 리소스 레코드, 도메인 이름 압축, 초장 텍스트 분할 및 TCP 길이 접두사 프레임을 지원하며, 디코딩 단계에서 압축 포인터의 점프 횟수와 방향을 엄격하게 제한합니다.

## 기능

- `A`, `AAAA`, `NS`, `CNAME`, `PTR`, `MX`, `TXT`, `SOA`, `SRV`, `TLSA`, `CAA`, `HINFO`, `OPT` 및 알 수 없는 타입인 `Raw`를 완벽하게 지원합니다.
- 도메인 이름 인코딩을 위해 고정 스택 용량의 압축 테이블을 내장하여 힙 기반 해시 테이블이 필요 없으며, RFC 2782에 따라 `SRV`의 대상 도메인 이름 압축을 비활성화합니다.
- 도메인 이름 디코딩 시 압축 포인터가 반드시 앞으로만 가리키도록 강제하며, 뒤쪽 점프, 자기 참조, 루프, 제한 초과 점프 횟수, 초장 레이블 및 초장 전체 이름을 거부합니다.
- 초장 `TXT`는 문자 섹션 상한에 따라 자동으로 분할 인코딩되며, 디코딩 시 손실 없이 결합하여 RSA-2048 공개 키 관련 레코드를 직접 지원합니다.
- `encode_with_limit`은 제한 초과 시 불완전한 레코드를 자동으로 롤백하고 `TC` 플래그를 설정하며 각 섹션 카운트를 업데이트합니다.
- `reverse_owner_key` 역순 소문자 키와 `normalize_name` 정규화 함수를 제공하여 정렬된 키-값 저장 및 와일드카드 접두사 폴백을 용이하게 합니다.
- `hinfo_rfc8482` 보조 생성 기능과 TCP 길이 접두사 프레임 인코딩/디코딩을 제공합니다.

## 사용법

```rust
use dns_wire::{
  CLASS_IN, EDNS_UDP_MAX, EdnsOpt, Header, Message, QType, Question, RCode, RData, ResourceRecord,
  decode_tcp_frame_len, encode_tcp_frame, hinfo_rfc8482, normalize_name, reverse_owner_key,
};

fn main() -> dns_wire::Result<()> {
  // 도메인 이름 정규화 및 역순 키 생성
  let owner = normalize_name("WWW.Example.COM.")?;
  let owner_key = reverse_owner_key("WWW.Example.COM.")?;
  println!("normalized: {owner}, key len: {}", owner_key.len());

  // 응답 메시지 헤더 생성
  let mut header = Header {
    id: 0x1a2b,
    ..Header::default()
  };
  header.set_response(true);
  header.set_aa(true);
  header.set_rcode(RCode::NoError);

  // 초장 TXT 자동 분할 인코딩, RFC 8482 HINFO 및 EDNS0 OPT 포함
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

  // 인코딩/디코딩 및 TCP 프레임 패킹
  let wire = msg.encode()?;
  let decoded = Message::decode(&wire)?;
  assert_eq!(decoded.answer_li.len(), msg.answer_li.len());
  assert_eq!(decoded.additional_li, msg.additional_li);

  let frame = encode_tcp_frame(&wire)?;
  let frame_len = decode_tcp_frame_len(&frame)?;
  assert_eq!(frame_len, wire.len());

  // 패킷 길이 제한 및 TC 플래그 자동 설정
  let limited = msg.encode_with_limit(80)?;
  let limited_msg = Message::decode(&limited)?;
  assert!(limited_msg.header.is_tc());
  assert!(limited.len() <= 80);
  Ok(())
}
```

## 인터페이스 설명

### 패킷 및 프레임

- `Message::encode`: 전체 DNS 패킷을 인코딩하여 바이트 배열을 반환합니다.
- `Message::encode_with_limit`: 바이트 상한에 따라 인코딩하며, 초과 시 현재 레코드를 롤백하고 `TC` 플래그를 설정한 후 다음 레코드를 잘라냅니다.
- `Message::decode`: 길이, 포인터 안전성, 각 레코드 경계 및 후행 바이트를 검증한 후 `Message`로 디코딩합니다.
- `encode_tcp_frame`: 2바이트 빅엔디언 길이 접두사를 추가하며, 빈 패킷과 초장 패킷을 거부합니다.
- `decode_tcp_frame_len`: 2바이트 빅엔디언 길이 접두사를 읽으며, 잘린 접두사와 길이 0을 거부합니다.
- `hinfo_rfc8482`: `CPU`가 `RFC8482`이고 `OS`가 비어 있는 `HINFO` 레코드 페이로드를 생성합니다.

### 도메인 이름 및 텍스트

- `normalize_name`: 레이블과 전체 이름의 길이를 검증하고, 마지막 단일 점을 제거한 후 ASCII 소문자로 변환합니다. 루트 도메인 이름은 빈 문자열을 반환합니다.
- `reverse_owner_key`: 레이블을 역순으로 ASCII 소문자 바이트를 `\0`로 구분하고 끝내며, 루트 도메인 이름은 빈 바이트 배열을 반환합니다.
- `encode_txt`: 임의 길이의 바이트 슬라이스를 여러 개의 길이 접두사 문자 섹션으로 분할하여 버퍼에 기록하며, 빈 입력 시 단일 0 바이트를 기록합니다.
- `decode_txt`: 연속된 문자 섹션을 읽어 손실 없이 바이트 배열로 결합합니다.

### 상수 및 타입

- 프로토콜 상수: `HEADER_LEN`, `EDNS_UDP_MAX`, `MAX_LABEL_LEN`, `MAX_NAME_LEN`, `MAX_PTR_JUMP`, `CLASS_IN` 및 메시지 헤더 플래그 `FLAG_*`
- 열거형 타입: `QType`, `RCode`, `RData`, `Error`
- 구조체: `Header`, `Question`, `ResourceRecord`, `EdnsOpt`, `Message`
