# mime_stream

단일 패스 스트리밍 RFC 5322 및 MIME 파서, 메시지 생성기, SMTP 점 투명 상태 머신.

이메일 수신, 인덱싱 및 전달 파이프라인을 대상으로 정규식 없이 인코딩 단어 디코딩, 임의 바이트 경계 스트리밍 파싱, 첨부 파일 원본 오프셋 위치 지정, 헤더 주입 방지 및 점 이중화 중복 제거를 구현합니다.

## 기능

- 임의 바이트 청크 입력을 지원하는 단일 패스 스트리밍 유한 상태 머신으로, 출력은 전체 패킷 파싱 결과와 일치
- 봉투 필드, 순환 카운트 및 순수 텍스트 요약본을 추출하며, 요약본은 UTF-8 문자 경계에 따라 안전하게 절단
- 다중 수준 `multipart` 첨부 파일이 원본 바이트 스트림에서 차지하는 시작 및 종료 구간을 정확하게 기록하며, 첨부 파일 본문은 캐시하지 않음
- 지나치게 긴 단일 헤더, 총 헤더 바이트 상한 초과 및 과도하게 깊은 중첩을 엄격하게 차단
- 정규식 없이 RFC 2047 인코딩 단어를 디코딩하며, Base64, Quoted-Printable 및 인접 단어의 공백 병합 지원
- 표준에 맞는 RFC 5322 메시지 생성기로, 헤더 이름과 헤더 값에 CRLF가 주입되는 것을 차단
- 할당 없이 SMTP RFC 5321 점 이중화 및 중복 제거 상태 머신을 구현하며, 소비된 바이트 수를 정확하게 반환

## 사용 예시

```rust
use mime_stream::{
  DotStep, DotStuffer, DotUnstuffer, MailBuilder, MimeParser, ParserCfg, Result, decode_rfc2047,
};

fn main() -> Result<()> {
  // 표준 RFC 5322 메시지 생성
  let raw = MailBuilder::new()
    .from("Alice <alice@example.com>")?
    .to("Bob <bob@example.com>")?
    .subject("=?UTF-8?B?5rWL6K+V?= =?UTF-8?Q?_?= =?UTF-8?Q?MIME?=")?
    .date("Mon, 22 Dec 2026 06:00:00 +0000")?
    .message_id("<demo-1@example.com>")?
    .received("from mail.example.com by mx.example.com; Mon, 22 Dec 2026 06:00:00 +0000")?
    .body_text("Hello, this is a streaming MIME demo.\n.leading dot line\n")
    .finish()?;

  // 작은 청크 단위로 파서에 스트리밍 입력
  let mut parser = MimeParser::new(ParserCfg::default());
  for chunk in raw.chunks(13) {
    parser.feed(chunk)?;
  }
  let mail = parser.finish()?;
  println!("subject={:?} received={}", mail.subject, mail.received_cnt);
  println!("snippet={:?}", mail.snippet);

  // RFC 2047 인코딩 단어 독립 디코딩
  let decoded = decode_rfc2047("=?UTF-8?B?5L2g5aW9?= =?UTF-8?Q?_Rust?=");
  println!("decoded={decoded}");

  // SMTP 점 이중화 및 중복 제거 왕복 처리
  let mut stuffed = Vec::new();
  let mut stuffer = DotStuffer::new();
  stuffer.push(&raw, &mut stuffed);
  stuffer.finish(&mut stuffed);

  let mut restored = Vec::new();
  let mut unstuffer = DotUnstuffer::new();
  let step = unstuffer.push(&stuffed, &mut restored)?;
  assert_eq!(
    step,
    DotStep::Done {
      consumed: stuffed.len()
    }
  );
  assert_eq!(restored, raw);
  println!("dot_roundtrip_len={}", restored.len());
  Ok(())
}
```

## 인터페이스 설명

- `ParserCfg`：스트리밍 파싱 상한 설정으로, `max_header_line_byte`, `max_header_total_byte`, `max_nest_depth` 및 `max_snippet_byte` 포함
- `MimeParser`：스트리밍 파싱 상태 머신으로, `new`, `feed`, `finish` 제공
- `ParsedMail`：파싱 결과로, `from`, `to_li`, `cc_li`, `subject`, `date`, `message_id`, `in_reply_to`, `auto_submitted`, `received_cnt`, `snippet` 및 `attachment_li` 포함
- `AttachmentMeta`：첨부 파일 메타데이터로, `part_idx`, `file_name`, `content_type`, `disposition`, `offset` 및 `len` 포함
- `decode_rfc2047`：정규식 없이 RFC 2047 인코딩 단어를 디코딩하며, UTF-8, ASCII 및 ISO-8859-1의 안전한 변환 지원
- `MailBuilder`：RFC 5322 메시지 생성기로, `from`, `to`, `cc`, `subject`, `date`, `message_id`, `reply_to`, `references`, `received`, `header`, `body_text` 및 `finish` 지원
- `DotStuffer`：SMTP 점 이중화 상태 머신으로, `new`, `push`, `finish` 제공
- `DotUnstuffer`：SMTP 점 중복 제거 상태 머신으로, `new`, `push` 제공하며 `DotStep`을 반환하여 종료 여부 및 소비된 바이트 수를 나타냄
- `Error`：오류 열거형으로, `HeaderTooLarge`, `HeaderLineTooLong`, `MaxNestDepth`, `CrlfInjection`, `MalformedHeader`, `MalformedMime` 및 `InvalidDotStream` 포함
