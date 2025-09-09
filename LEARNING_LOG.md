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
   - 네트워킹: Quinn (QUIC) 또는 WebSocket
   - 직렬화: Serde + Bincode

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

## 📊 진행 상황

- [x] 프로젝트 초기 설정
- [x] 기본 서버 구조 생성
- [ ] Rust 기초 학습 중...
- [ ] Bevy 설치 및 설정
- [ ] 첫 번째 프로토타입