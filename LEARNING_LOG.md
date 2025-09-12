# 🎮 Rust 멀티플레이 RPG 게임 개발 학습 일지

## 📚 목표
Rust와 Bevy를 배우면서 멀티플레이 RPG 게임 만들기

## 🗺️ 학습 로드맵

### Phase 1: Rust 기초 (현재)
- [ ] 소유권(Ownership) 개념
- [ ] 차용(Borrowing)과 참조
- [ ] 생명주기(Lifetimes)
- [ ] 에러 처리 (Result, Option)
- [ ] 트레이트(Traits)
- [ ] 비동기 프로그래밍 (async/await)

### Phase 2: Bevy 기초
- [ ] ECS (Entity Component System) 이해
- [ ] 기본 2D 렌더링
- [ ] 입력 처리
- [ ] 리소스 관리
- [ ] 이벤트 시스템

### Phase 3: 네트워킹
- [ ] 서버-클라이언트 아키텍처
- [ ] 메시지 프로토콜 설계
- [ ] 상태 동기화
- [ ] 지연 보상

### Phase 4: 게임 기능
- [ ] 월드 시스템
- [ ] 플레이어 이동
- [ ] 상호작용
- [ ] UI/UX

---

## 📝 학습 노트

### 2025-01-09 - 프로젝트 시작

#### 오늘 배운 것
1. **프로젝트 구조 설정**
   - Cargo workspace 구조
   - 서버/클라이언트 분리
   - 모듈 시스템

2. **Rust 게임 엔진 조사**
   - Bevy: ECS 기반, 모바일 지원
   - Fyrox: 3D 특화
   - Macroquad: 간단한 2D
   - ggez: 초보자 친화적

3. **선택한 기술 스택**
   - 서버: Tokio (비동기 런타임)
   - 클라이언트: Bevy (게임 엔진)
   - 네트워킹: **Quinn (QUIC)** - 확정
   - 직렬화: Serde + Bincode

#### QUIC 네트워킹 선택 이유
- **낮은 지연시간**: UDP 기반이지만 TCP의 신뢰성 제공
- **멀티플렉싱**: 하나의 연결로 여러 스트림 처리 (채팅, 게임 상태, 파일 전송 등)
- **연결 마이그레이션**: 네트워크 변경 시에도 연결 유지
- **HTTP/3 기반**: 현대적인 웹 표준
- **Quinn 라이브러리**: Rust 생태계에서 가장 성숙한 QUIC 구현

#### 다음 목표
- Rust 소유권 시스템 깊이 이해하기
- 간단한 Bevy 예제 실행해보기

---

## 🔧 프로젝트 구조

```
multiplayer_game/
├── server/          # 게임 서버 (Tokio)
│   └── src/
│       ├── main.rs
│       ├── game/    # 게임 로직
│       ├── network/ # 네트워크 처리
│       └── world/   # 월드 관리
├── client/          # 게임 클라이언트 (Bevy) - 추가 예정
└── shared/          # 공유 코드 - 추가 예정
```

## 💡 유용한 리소스

### Rust 학습
- [The Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings](https://github.com/rust-lang/rustlings)

### Bevy 학습
- [Bevy Book](https://bevyengine.org/learn/book/)
- [Bevy Examples](https://github.com/bevyengine/bevy/tree/main/examples)
- [Unofficial Bevy Cheat Book](https://bevy-cheatbook.github.io/)

### 게임 개발
- [Game Programming Patterns](https://gameprogrammingpatterns.com/)
- [Networked Physics](https://gafferongames.com/)

---

## 🐛 문제 해결 기록

### rustfmt 설치 문제
- **문제**: Mason에서 rustfmt가 deprecated로 표시
- **해결**: `rustup component add rustfmt` 사용

### rust-analyzer 설치 문제
- **문제**: rust-analyzer가 공식 toolchain에 없음
- **해결**: `rustup component add rust-analyzer`

---

## 🚀 개발 순서 (추천)

### Phase 1: 기본 구조 구현 (현재 단계)
1. **게임 기본 구조체들** 
   - Player 구조체 (ID, 위치, 상태)
   - Item 시스템 기초
   - World 좌표 시스템

2. **메시지 프로토콜 설계**
   - 클라이언트 ↔ 서버 통신 프로토콜
   - Serde로 직렬화 가능한 구조

3. **QUIC 네트워킹 기초**
   - Quinn을 사용한 기본 서버/클라이언트 연결
   - 메시지 송수신 테스트

### Phase 2: 게임 로직 구현
4. **플레이어 관리 시스템**
   - 다중 플레이어 세션 관리
   - 플레이어 상태 동기화

5. **기본 게임 기능**
   - 플레이어 이동
   - 간단한 상호작용

### Phase 3: Bevy 클라이언트
6. **Bevy 클라이언트 프로젝트 생성**
7. **서버와 연결 테스트**
8. **기본 렌더링과 UI**

### 🎯 지금 당장 시작하기 좋은 것
**Player 구조체부터 시작하는 것을 추천!**
- 가장 기본이 되는 구조
- 다른 모든 시스템의 기반
- Rust 소유권 시스템 학습에 좋음

---

## 📊 진행 상황

- [x] 프로젝트 초기 설정
- [x] 기본 서버 구조 생성  
- [x] QUIC 네트워킹 기술 스택 확정
- [x] Rust nightly 설치 (edition 2024 지원)
- [x] **완료**: Player 구조체 구현 (UUID v7 포함)
- [ ] **진행 중**: QUIC 클라이언트 테스트 계획
- [ ] QUIC 기본 연결 구현
- [ ] Bevy 설치 및 설정

---

### 2025-01-13 - QUIC 클라이언트 테스트 계획 수립

#### 🎯 클라이언트 테스트 로드맵

**Phase 1: QUIC 기본 연결 테스트**
1. **현재 TCP 서버 → QUIC 서버로 변경**
   - `src/main.rs` 수정
   - Quinn 라이브러리 사용
   - 인증서 생성 (자체 서명)

2. **간단한 콘솔 클라이언트 생성**
   - `examples/simple_client.rs` 생성
   - QUIC 연결 시도
   - "Hello, Server!" 메시지 전송

3. **기본 메시지 송수신 테스트**
   - 서버: "Hello, Client!" 응답
   - 양방향 통신 확인
   - 연결 종료 처리

**Phase 2: Player 데이터 송수신**
4. **메시지 프로토콜 정의**
   - `src/network/protocol.rs` 생성
   - Serde로 직렬화 가능한 메시지 구조체
   - PlayerCreate, PlayerMove 등 기본 메시지

5. **Player 구조체 전송 테스트**
   - 클라이언트: Player 생성 → JSON 직렬화 → 서버 전송
   - 서버: 수신 → Player 구조체로 역직렬화 → 응답
   - 연결된 플레이어 목록 관리

**Phase 3: 멀티플레이어 기초**
6. **다중 클라이언트 테스트**
   - 여러 클라이언트 동시 연결
   - 플레이어 간 위치 정보 공유
   - 간단한 채팅 시스템

**Phase 4: Bevy 클라이언트 (향후)**
7. **Bevy 프로젝트 생성**
   - `client/` 디렉토리에 별도 Cargo 프로젝트
   - 기본 2D 렌더링 설정
   - QUIC 클라이언트 통합

8. **시각적 확인**
   - 플레이어 스프라이트 표시
   - 실시간 위치 업데이트
   - 기본 UI (연결 상태, 플레이어 정보)

#### 🛠️ 기술적 구현 세부사항

**QUIC 서버 구현**:
- Quinn 0.11 사용
- 자체 서명 인증서 (개발용)
- 비동기 스트림 처리
- 에러 처리 및 로깅

**메시지 프로토콜**:
- JSON 기반 (추후 Bincode로 최적화 가능)
- 메시지 타입별 enum 정의
- 버전 관리 고려

**클라이언트 아키텍처**:
- 콘솔 앱: 빠른 테스트용
- Bevy 클라이언트: 게임 렌더링용
- 공통 네트워크 코드 shared 모듈로 분리

#### 📝 다음 구현할 것
1. **QUIC 서버 변경** - `src/main.rs` 수정
2. **간단한 클라이언트** - `examples/simple_client.rs` 생성
3. **인증서 생성** - 개발용 자체 서명 인증서

#### 🔍 학습 포인트
- QUIC 프로토콜 기초
- Rust 비동기 프로그래밍 (async/await)
- 네트워크 에러 처리
- 직렬화/역직렬화 (Serde)
- 멀티플레이어 상태 관리

#### ⚠️ 예상 문제점
- QUIC 인증서 설정
- 방화벽 및 포트 설정
- 비동기 코드 디버깅
- 네트워크 지연 처리