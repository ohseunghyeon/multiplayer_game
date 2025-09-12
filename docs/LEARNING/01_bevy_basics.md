# 📚 Bevy 기초 학습

## 오늘의 목표
2D 탑다운 뷰로 플레이어가 움직이고 몬스터와 싸우는 프로토타입 만들기

## Step 1: Bevy 프로젝트 생성

### 명령어
```bash
# 1. 클라이언트 폴더 생성
cargo new client --bin

# 2. 클라이언트 폴더로 이동
cd client
```

### Cargo.toml 수정
```toml
[package]
name = "mmorpg-client"
version = "0.1.0"
edition = "2021"

[dependencies]
bevy = "0.14"
rand = "0.8"

# 개발 시 컴파일 최적화 (빠른 컴파일 + 적당한 성능)
[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

## Step 2: 기본 게임 구조

### main.rs 기본 구조
```rust
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (
            player_movement,
            monster_movement,
            combat_system,
        ))
        .run();
}
```

## Step 3: 컴포넌트 정의

### 게임에 필요한 컴포넌트들
```rust
// 플레이어 마커
#[derive(Component)]
struct Player;

// 몬스터 마커
#[derive(Component)]
struct Monster;

// 체력 컴포넌트
#[derive(Component)]
struct Health {
    current: i32,
    max: i32,
}

// 공격력
#[derive(Component)]
struct Damage {
    value: i32,
}

// 이동 속도
#[derive(Component)]
struct Speed {
    value: f32,
}
```

## Step 4: 시스템 구현

### 플레이어 이동 시스템
```rust
fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Transform, &Speed), With<Player>>,
    time: Res<Time>,
) {
    for (mut transform, speed) in query.iter_mut() {
        let mut direction = Vec3::ZERO;
        
        if keyboard.pressed(KeyCode::KeyW) {
            direction.y += 1.0;
        }
        if keyboard.pressed(KeyCode::KeyS) {
            direction.y -= 1.0;
        }
        if keyboard.pressed(KeyCode::KeyA) {
            direction.x -= 1.0;
        }
        if keyboard.pressed(KeyCode::KeyD) {
            direction.x += 1.0;
        }
        
        if direction.length() > 0.0 {
            direction = direction.normalize();
            transform.translation += direction * speed.value * time.delta_seconds();
        }
    }
}
```

## Bevy ECS 핵심 개념

### 1. Entity (엔티티)
- 게임 오브젝트의 고유 ID
- 그 자체로는 아무 데이터도 없음

### 2. Component (컴포넌트)
- 순수한 데이터 구조체
- `#[derive(Component)]` 매크로 필요
- 예: Position, Health, Sprite

### 3. System (시스템)
- 게임 로직을 담당하는 함수
- Query를 통해 컴포넌트 접근
- 매 프레임 또는 특정 시점에 실행

### 4. Resource (리소스)
- 전역 데이터 (시간, 입력, 설정 등)
- `Res<T>` 또는 `ResMut<T>`로 접근

## Rust 학습 포인트

### 1. 소유권과 Query
```rust
// Query는 컴포넌트를 "빌려온다"
Query<&Transform>       // 불변 참조
Query<&mut Transform>   // 가변 참조
Query<(Entity, &Transform, &Health)>  // 여러 컴포넌트
```

### 2. 트레이트와 derive
```rust
#[derive(Component, Debug, Clone)]
// derive는 트레이트를 자동 구현
// Component: Bevy 컴포넌트로 사용 가능
// Debug: println!("{:?}", component) 가능
// Clone: .clone() 메서드 사용 가능
```

### 3. 패턴 매칭과 반복
```rust
// for 루프에서 구조 분해
for (mut transform, speed) in query.iter_mut() {
    // transform과 speed 사용
}
```

## 실행 명령
```bash
# 개발 모드 실행
cargo run

# 에러 확인 (실행 없이)
cargo check

# 테스트 실행
cargo test
```

## 다음 단계
1. 몬스터 AI 구현
2. 충돌 감지
3. 전투 시스템
4. 아이템 드롭

---
*작성일: 2025-01-09*