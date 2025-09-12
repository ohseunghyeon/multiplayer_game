# 🎮 Multiplayer RPG Game Project Context

## 프로젝트 개요
- **목적**: Rust와 Bevy를 학습하면서 멀티플레이 RPG 게임 개발
- **학습자**: Python/JS 10년차 개발자, Rust 입문
- **목표**: 드넓은 세상에서 플레이어들이 돌아다니고 만날 수 있는 RPG
- **플랫폼**: 모바일 클라이언트 (Android/iOS)

## 기술 스택 결정사항
- **서버**: Rust + Tokio (비동기 런타임)
- **클라이언트**: Rust + Bevy (게임 엔진)
- **네트워킹**: Quinn (QUIC) 또는 WebSocket
- **직렬화**: Serde + Bincode
- **데이터베이스**: 미정

## 현재 진행 상황
- ✅ 기본 서버 구조 생성 완료
- ✅ 학습 문서 시스템 구축 (LEARNING_LOG.md)
- 🔄 Rust 기초 문법 학습 중 (소유권 개념)
- ⏳ Bevy 엔진 학습 예정
- ⏳ 클라이언트 구현 예정

## 학습 방식
- **교육 중심**: 코드는 학습자가 직접 작성
- **개념 설명**: AI는 개념 설명과 가이드 제공
- **문서화**: 모든 학습 내용을 프로젝트에 기록

## 프로젝트 구조
```
multiplayer_game/
├── src/                 # 서버 코드
│   ├── main.rs         # TCP 서버 (포트 8080)
│   ├── game/           # 게임 로직 모듈
│   ├── network/        # 네트워크 모듈
│   └── server/         # 서버 모듈
├── client/             # (예정) Bevy 클라이언트
├── shared/             # (예정) 공유 프로토콜
├── LEARNING_LOG.md     # 학습 일지
└── .claude/            # AI 컨텍스트
```

## 주요 학습 주제
1. **Rust 기초**
   - 소유권(Ownership) ← 현재 위치
   - 차용(Borrowing)과 참조
   - 생명주기(Lifetimes)
   - 에러 처리
   - 트레이트(Traits)
   - 비동기 프로그래밍

2. **Bevy 게임 엔진**
   - ECS (Entity Component System)
   - 2D/3D 렌더링
   - 입력 처리
   - 리소스 관리
   - 이벤트 시스템

3. **게임 개발**
   - 월드 시스템
   - 플레이어 동기화
   - 네트워크 프로토콜
   - 모바일 최적화

## 게임 디자인 목표
- **장르**: 판타지 MMORPG with 샌드박스 요소
- **목표 동접**: 10만 명
- **핵심 플레이**: 
  1. 몬스터 사냥과 아이템 획득 (현재 집중)
  2. 자원 수집 (나무, 광물)
  3. 생활 콘텐츠 (건설, 낚시, 농사)
- **진행 방식**: 2D 프로토타입 → 2.5D → 3D
- **현재 단계**: 2D 탑다운 전투 시스템 구현

## 해결한 문제들
1. rustfmt 설치: `rustup component add rustfmt`
2. rust-analyzer 설치: `rustup component add rust-analyzer`

## 다음 단계
1. Rust 소유권 개념 완전 이해
2. 간단한 Bevy "Hello World" 예제
3. 서버-클라이언트 통신 프로토타입

## 참고 자료
- [The Rust Book](https://doc.rust-lang.org/book/)
- [Bevy Book](https://bevyengine.org/learn/book/)
- [Unofficial Bevy Cheat Book](https://bevy-cheatbook.github.io/)

---
*이 문서는 AI가 프로젝트 컨텍스트를 기억하기 위한 참조 문서입니다.*