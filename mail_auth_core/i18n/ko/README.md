# mail_auth_core

순수 비 IO 이메일 인증 원시 라이브러리로, DKIM, SPF 단계별 상태 머신 및 DMARC 정책 파싱/정렬을 포함하며 정규식과 serde에 의존하지 않습니다.

## 핵심 기능

- DKIM 키 및 서명: RSA-2048-SHA256 및 Ed25519-SHA256 지원, RSA 개인 키는 고정 256바이트 빅엔디안 소수 `p || q`로 압축 인코딩하여 양방향 손실 없이 복원 가능
- DKIM 정규화 및 서명 검증: 정규식 없이 서명 헤더 파싱, `relaxed` 및 `simple` 헤더/바디 정규화, 접힌 헤더 복원, 상향식 중복 헤더 선택 및 TXT / 원시 공개 키 바이트 서명 검증 지원
- SPF 단계별 상태 머신: 비 IO로 `v=spf1` 메커니즘 및 수정자 평가 구동, 최대 10회 DNS 메커니즘 쿼리와 최대 2회 빈 쿼리 차단 제한 엄격 준수
- DMARC 정책 파싱 및 정렬: `p`, `sp`, `adkim`, `aspf`, `pct`, `rua`, `ruf` 태그 파싱, 엄격 및 느슨한 조직 도메인 정렬과 사용자 정의 조직 도메인 추출 함수 지원
- 필요에 따른 기능 선택: 기본 `send` + `verify` 지원, `send` 또는 `verify` 단독 활성화 가능

## 사용 예시

```rust
use std::net::{IpAddr, Ipv4Addr};

use mail_auth_core::{
  DkimKey, DkimSigner, DmarcPolicy, RsaKeyPair, SpfDnsAnswer, SpfEval, SpfQueryKind, SpfStep,
  ed25519_from_seed, rsa_pq_from_bytes, rsa_pq_to_bytes, verify_dkim_msg,
};

fn run() -> mail_auth_core::Result<()> {
  let raw_msg = b"From: alice@mail.example.com\r\n\
To: bob@example.org\r\n\
Subject: Hello\r\n\
\r\n\
Plain message body.  \r\n\r\n";

  // 1. RSA-2048 압축 (p, q) 내보내기/복원 및 DKIM 서명 검증 왕복
  let rsa_key = RsaKeyPair::from_seed([7u8; 32])?;
  let pq = rsa_pq_to_bytes(&rsa_key)?;
  let restored_rsa = rsa_pq_from_bytes(&pq)?;
  let rsa_txt = restored_rsa.dkim_txt_value()?;
  let rsa_signer = DkimSigner::new("example.com", "s1", DkimKey::Rsa(restored_rsa));
  let rsa_sig_hdr = rsa_signer.sign(raw_msg)?;
  let mut rsa_signed_msg = format!("{rsa_sig_hdr}\r\n").into_bytes();
  rsa_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&rsa_signed_msg, &rsa_txt)?;

  // 2. Ed25519 서명 검증 왕복
  let ed_key = ed25519_from_seed(&[42u8; 32]);
  let ed_txt = ed_key.dkim_txt_value();
  let ed_signer = DkimSigner::new("example.com", "ed1", DkimKey::Ed25519(ed_key));
  let ed_sig_hdr = ed_signer.sign(raw_msg)?;
  let mut ed_signed_msg = format!("{ed_sig_hdr}\r\n").into_bytes();
  ed_signed_msg.extend_from_slice(raw_msg);
  verify_dkim_msg(&ed_signed_msg, &ed_txt)?;

  // 3. SPF 비 IO 단계별 상태 머신
  let client_ip = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 12));
  let mut spf = SpfEval::new(client_ip, "example.com");
  let spf_outcome = loop {
    match spf.step() {
      SpfStep::NeedDns { qtype, name } => {
        let answer = match (qtype, name.as_str()) {
          (SpfQueryKind::Txt, "example.com") => {
            SpfDnsAnswer::Txt(vec!["v=spf1 ip4:198.51.100.0/24 -all".to_owned()])
          }
          _ => SpfDnsAnswer::NotFound,
        };
        spf.feed_dns(answer);
      }
      SpfStep::Done(outcome) => break outcome,
    }
  };
  println!("SPF outcome: {spf_outcome:?}");

  // 4. DMARC 정책 파싱 및 정렬 판정
  let policy = DmarcPolicy::parse(
    "v=DMARC1; p=reject; sp=quarantine; adkim=r; aspf=s; pct=100; rua=mailto:dmarc@example.com",
  )?;
  let res = policy.evaluate_default("mail.example.com", &["example.com"], Some("example.com"), true);
  println!("DMARC result: {res:?}");

  Ok(())
}
```
