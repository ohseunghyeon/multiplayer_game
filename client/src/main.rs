use bevy::prelude::*;

// ========================================
// Bevy ECS 컴포넌트 정의
// ========================================
// ECS(Entity Component System) 패턴:
// - Entity: 게임 오브젝트의 고유 ID
// - Component: 순수한 데이터 구조체 (로직 없음)
// - System: 컴포넌트를 처리하는 로직 함수

/// 플레이어 컴포넌트 - 플레이어 엔티티를 식별하는 마커
#[derive(Component)]
struct Player {
    name: String,
}

/// 몬스터 컴포넌트 - 몬스터 엔티티를 식별하는 마커
#[derive(Component)]
struct Monster {
    id: u32,
}

/// 체력 컴포넌트 - 플레이어와 몬스터가 공유하는 체력 시스템
#[derive(Component)]
struct Health {
    current: i32,
    max: i32,
}

/// 공격력 컴포넌트
#[derive(Component)]
struct Damage {
    value: i32,
}

/// 이동 속도 컴포넌트
#[derive(Component)]
struct Speed {
    value: f32,  // pixels per second
}

// ========================================
// 메인 앱 설정
// ========================================
fn main() {
    App::new()
        // Bevy 기본 플러그인들 (렌더링, 입력, 시간 등)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Fantasy MMORPG Prototype".to_string(),
                resolution: (1024.0, 768.0).into(),
                ..default()
            }),
            ..default()
        }))
        // Startup: 앱 시작 시 한 번만 실행
        .add_systems(Startup, setup)
        // Update: 매 프레임마다 실행
        .add_systems(Update, (
            player_movement,    // 플레이어 이동 처리
            monster_movement,   // 몬스터 AI
            combat_system,      // 전투 로직
        ))
        .run();
}

// ========================================
// 게임 초기 설정
// ========================================
fn setup(mut commands: Commands) {
    // Commands: 엔티티를 생성/삭제하는 커맨드 버퍼
    
    // 2D 카메라 생성 (화면에 렌더링하기 위해 필수)
    commands.spawn(Camera2dBundle::default());
    
    // ========== 플레이어 생성 ==========
    // spawn()으로 엔티티 생성, 튜플로 여러 컴포넌트를 한번에 추가
    commands.spawn((
        // SpriteBundle: 2D 스프라이트 렌더링에 필요한 컴포넌트 묶음
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(0.25, 0.75, 0.25),  // 초록색
                custom_size: Some(Vec2::new(30.0, 30.0)),  // 30x30 픽셀
                ..default()  // 나머지는 기본값
            },
            // Transform: 위치, 회전, 크기 정보
            // z=1로 설정해서 플레이어가 배경보다 위에 렌더링
            transform: Transform::from_xyz(0.0, 0.0, 1.0),
            ..default()
        },
        // 커스텀 컴포넌트들 추가
        Player {
            name: "Hero".to_string(),
        },
        Health { current: 100, max: 100 },
        Damage { value: 10 },
        Speed { value: 200.0 },  // 초당 200픽셀 이동
    ));
    
    // ========== 몬스터 생성 ==========
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(0.75, 0.25, 0.25),  // 빨간색
                custom_size: Some(Vec2::new(25.0, 25.0)),  // 25x25 픽셀
                ..default()
            },
            transform: Transform::from_xyz(200.0, 100.0, 0.0),  // 초기 위치
            ..default()
        },
        Monster { id: 1 },
        Health { current: 50, max: 50 },
        Damage { value: 5 },
        Speed { value: 50.0 },  // 플레이어보다 느림
    ));
    
    // ========== 배경 생성 ==========
    commands.spawn(SpriteBundle {
        sprite: Sprite {
            color: Color::rgb(0.3, 0.3, 0.3),  // 회색
            custom_size: Some(Vec2::new(2000.0, 2000.0)),  // 큰 배경
            ..default()
        },
        // z=-1로 설정해서 배경이 가장 아래에 렌더링
        transform: Transform::from_xyz(0.0, 0.0, -1.0),
        ..default()
    });
}

// ========================================
// 플레이어 이동 시스템
// ========================================
fn player_movement(
    // Res<T>: 전역 리소스에 대한 읽기 전용 접근
    keyboard: Res<ButtonInput<KeyCode>>,
    // Query: 특정 컴포넌트를 가진 엔티티들을 조회
    // &mut Transform: Transform에 대한 가변 참조 (수정 가능)
    // &Speed: Speed에 대한 불변 참조 (읽기만)
    // With<Player>: Player 컴포넌트를 가진 엔티티만 조회
    mut query: Query<(&mut Transform, &Speed), With<Player>>,
    time: Res<Time>,  // 프레임 간 시간 정보
) {
    // iter_mut(): 쿼리 결과를 가변 반복자로 순회
    for (mut transform, speed) in query.iter_mut() {
        let mut direction = Vec3::ZERO;
        
        // WASD 키보드 입력 체크
        // pressed(): 키가 계속 눌려있는지 확인
        if keyboard.pressed(KeyCode::KeyW) {
            direction.y += 1.0;  // 위로
        }
        if keyboard.pressed(KeyCode::KeyS) {
            direction.y -= 1.0;  // 아래로
        }
        if keyboard.pressed(KeyCode::KeyA) {
            direction.x -= 1.0;  // 왼쪽
        }
        if keyboard.pressed(KeyCode::KeyD) {
            direction.x += 1.0;  // 오른쪽
        }
        
        // 대각선 이동 시 속도가 빨라지는 것을 방지
        // normalize()로 벡터 길이를 1로 만듦
        if direction.length() > 0.0 {
            direction = direction.normalize();
            // delta_seconds(): 이전 프레임과의 시간 차이
            // 프레임레이트와 무관하게 일정한 속도 보장
            transform.translation += direction * speed.value * time.delta_seconds();
        }
    }
}

// ========================================
// 몬스터 AI 시스템
// ========================================
fn monster_movement(
    // With<Monster>: 몬스터 컴포넌트를 가진 엔티티만
    mut monsters: Query<(&mut Transform, &Speed), With<Monster>>,
    // Without<Monster>: 몬스터가 아닌 플레이어만 조회
    // Query 충돌 방지를 위해 Without 사용
    player: Query<&Transform, (With<Player>, Without<Monster>)>,
    time: Res<Time>,
) {
    // get_single(): 단일 엔티티 가져오기
    // let-else 패턴: 실패 시 즉시 리턴 (Rust의 특징적인 에러 처리)
    let Ok(player_transform) = player.get_single() else {
        return;  // 플레이어가 없으면 종료
    };
    
    for (mut monster_transform, speed) in monsters.iter_mut() {
        // 플레이어를 향한 방향 벡터 계산
        let direction = (player_transform.translation - monster_transform.translation).normalize();
        
        // 플레이어와의 거리 계산
        let distance = player_transform.translation.distance(monster_transform.translation);
        
        // 추적 범위: 50픽셀 이상, 300픽셀 이하
        // 너무 가까우면 멈추고, 너무 멀면 추적 안함
        if distance > 50.0 && distance < 300.0 {
            monster_transform.translation.x += direction.x * speed.value * time.delta_seconds();
            monster_transform.translation.y += direction.y * speed.value * time.delta_seconds();
        }
    }
}

// ========================================
// 전투 시스템
// ========================================
fn combat_system(
    mut commands: Commands,
    // Entity: 엔티티의 고유 ID, despawn에 필요
    monsters: Query<(Entity, &Transform, &Health), With<Monster>>,
    player: Query<(&Transform, &Damage), With<Player>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    // Local<T>: 시스템 내부 상태 저장 (함수 호출 간 유지)
    mut last_attack: Local<f32>,  // 마지막 공격 시간 추적
    time: Res<Time>,
) {
    // 공격 쿨다운 타이머 업데이트
    *last_attack += time.delta_seconds();
    
    // just_pressed(): 키가 방금 눌렸는지 확인 (한 번만 트리거)
    // 0.5초 쿨다운 체크
    if keyboard.just_pressed(KeyCode::Space) && *last_attack > 0.5 {
        let Ok((player_transform, damage)) = player.get_single() else {
            return;
        };
        
        // 모든 몬스터를 순회하며 공격 범위 체크
        for (monster_entity, monster_transform, health) in monsters.iter() {
            let distance = player_transform.translation.distance(monster_transform.translation);
            
            // 공격 범위: 50픽셀 이내
            if distance < 50.0 {
                // 디버그 출력
                println!("Hit monster! Damage: {}, Monster HP: {}/{}", 
                    damage.value, health.current, health.max);
                
                // TODO: 실제 체력 감소 로직 구현 필요
                // 현재는 단순히 몬스터 제거
                if health.current <= damage.value {
                    // despawn(): 엔티티와 모든 컴포넌트 제거
                    commands.entity(monster_entity).despawn();
                    println!("Monster defeated!");
                }
                
                // 쿨다운 리셋
                *last_attack = 0.0;
                break;  // 한 번에 하나의 몬스터만 공격
            }
        }
    }
}

// ========================================
// Rust 학습 포인트 정리
// ========================================
// 1. 소유권: Query는 컴포넌트를 "빌려온다" (&, &mut)
// 2. 패턴 매칭: let-else로 간결한 에러 처리
// 3. 트레이트: #[derive(Component)]로 자동 구현
// 4. 제네릭: Query<T>, Res<T>, Local<T>
// 5. 튜플: 여러 컴포넌트를 한번에 처리
// ========================================