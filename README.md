# 🎮 Fantasy MMORPG Prototype

판타지 세계관의 대규모 멀티플레이어 RPG 게임 프로토타입입니다.

## 🎯 프로젝트 목표
- **목표 동접**: 10만 명
- **게임 스타일**: 2D 프로토타입 → 2.5D → 3D 진화
- **핵심 플레이**: 몬스터 사냥, 아이템 획득, 자원 수집, 생활 콘텐츠

## 🚀 빠른 시작

### 클라이언트 실행
```bash
cd client
cargo run
```

### 조작법
- **WASD**: 플레이어 이동
- **Space**: 몬스터 공격 (근접해야 함)

## 📊 현재 진행 상황
- ✅ 기본 2D 플레이어 이동
- ✅ 몬스터 AI (플레이어 추적)
- ✅ 기본 전투 시스템
- 🔄 체력 시스템 개선 중
- ⏳ 아이템 드롭 예정
- ⏳ 네트워크 연결 예정

## 🏗️ 기술 스택
- **언어**: Rust 1.89.0
- **게임 엔진**: Bevy 0.16.1
- **서버**: Tokio (비동기)
- **네트워킹**: QUIC/WebSocket (예정)

## 📁 프로젝트 구조
```
multiplayer_game/
├── client/           # Bevy 게임 클라이언트
├── src/              # 서버 코드
├── docs/             # 문서 및 학습 자료
│   ├── DESIGN/       # 게임 디자인 문서
│   └── LEARNING/     # 학습 노트
└── .claude/          # AI 컨텍스트
```

## 📚 문서
- [게임 비전](docs/DESIGN/game_vision.md)
- [현재 진행 상황](docs/LEARNING/02_current_progress.md)
- [Bevy 학습](docs/LEARNING/01_bevy_basics.md)

## 🔧 개발 환경 요구사항
- Rust 1.70+
- Cargo

## 💡 학습 목적
이 프로젝트는 Rust와 Bevy를 학습하면서 실제 게임을 만드는 교육적 목적을 포함합니다.

---
*Made with ❤️ using Rust and Bevy*