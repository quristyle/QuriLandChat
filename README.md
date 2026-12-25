# LandChat

제로 컨피그 로컬 네트워크(LAN) 메신저입니다.  
실행하면 같은 네트워크의 사용자가 자동으로 목록에 나타나고, 선택 즉시 1:1·그룹 대화 및 파일 전송이 가능합니다.

## 주요 특징

- **무설정 자동 발견**: 서버나 계정 없이 실행만으로 LAN 내 상대를 자동 탐색합니다.
- **종단 암호화(E2E)**: 모든 대화와 파일은 Noise 세션으로 암호화되어 전송·저장됩니다.
- **안전한 파일 수신**: 수신 파일은 격리 및 검사 단계를 거쳐 승인 후 저장됩니다.
- **내장 아바타**: 폐쇄망에서도 외부 의존 없이 `boring-avatars`(Beam·Marble·Pixel·Ring) 아바타를 생성·공유합니다.
- **릴레이 서버(선택)**: 설정에서 서버(`landchat.jsini.co.kr`)를 지정하면 다른 망의 상대와도 통신할 수 있습니다.

## 개발 실행 및 테스트

```bat
:: 단일 실행 (실행 중인 인스턴스 종료 후 빌드·실행)
devrun.bat

:: PC 1대 멀티 테스트 (userA, userB, userC 3개 인스턴스 동시 실행)
devrun-multi.bat
devrun-multi.bat --fresh   :: 테스트 데이터 초기화 후 실행
devrun-multi.bat --stop    :: 실행 중인 테스트 인스턴스 종료
```

## 빌드 및 전체 테스트

```bat
cargo build -p landchat
cargo test --workspace
```

- 홈페이지: <https://jsini.co.kr>
