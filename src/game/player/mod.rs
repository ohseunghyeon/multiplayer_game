use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 플레이어의 위치 정보
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Position {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Position {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// 원점 (0, 0, 0)
    pub fn origin() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }

    /// 두 위치 사이의 거리 계산
    pub fn distance_to(&self, other: &Position) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

/// 플레이어 상태
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum PlayerState {
    /// 온라인 상태
    Online,
    /// 오프라인 상태
    Offline,
    /// 게임 중 (전투, 크래프팅 등)
    InGame,
    /// 대기 중
    Idle,
    /// 연결 끊김
    Disconnected,
}

/// 플레이어 직업/클래스
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum PlayerClass {
    /// 전사 - 근접 전투 특화
    Warrior,
    /// 마법사 - 마법 공격 특화
    Mage,
    /// 궁수 - 원거리 공격 특화
    Archer,
    /// 도적 - 은밀성과 민첩성 특화
    Rogue,
    /// 성직자 - 치유와 지원 특화
    Cleric,
    /// 공예가 - 아이템 제작 특화
    Crafter,
}

/// 플레이어 스탯
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerStats {
    /// 레벨
    pub level: u32,
    /// 경험치
    pub experience: u64,
    /// 체력
    pub health: u32,
    /// 최대 체력
    pub max_health: u32,
    /// 마나/에너지
    pub mana: u32,
    /// 최대 마나/에너지
    pub max_mana: u32,
    /// 공격력
    pub attack: u32,
    /// 방어력
    pub defense: u32,
    /// 속도
    pub speed: u32,
}

impl Default for PlayerStats {
    fn default() -> Self {
        Self {
            level: 1,
            experience: 0,
            health: 100,
            max_health: 100,
            mana: 50,
            max_mana: 50,
            attack: 10,
            defense: 5,
            speed: 10,
        }
    }
}

/// 메인 플레이어 구조체
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    /// 고유 ID
    pub id: Uuid,
    /// 플레이어 이름
    pub name: String,
    /// 현재 위치
    pub position: Position,
    /// 현재 상태
    pub state: PlayerState,
    /// 직업/클래스
    pub class: PlayerClass,
    /// 스탯 정보
    pub stats: PlayerStats,
    /// 마지막 로그인 시간
    pub last_login: DateTime<Utc>,
    /// 계정 생성 시간
    pub created_at: DateTime<Utc>,
}

impl Player {
    /// 새로운 플레이어 생성
    pub fn new(name: String, class: PlayerClass) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::now_v7(), // 시간 기반 UUID v7
            name,
            position: Position::origin(),
            state: PlayerState::Online,
            class,
            stats: PlayerStats::default(),
            last_login: now,
            created_at: now,
        }
    }

    /// 플레이어 이동
    pub fn move_to(&mut self, new_position: Position) {
        self.position = new_position;
    }

    /// 상태 변경
    pub fn set_state(&mut self, state: PlayerState) {
        self.state = state;
    }

    /// 로그인 시간 업데이트
    pub fn update_last_login(&mut self) {
        self.last_login = Utc::now();
    }

    /// 체력 회복
    pub fn heal(&mut self, amount: u32) {
        self.stats.health = (self.stats.health + amount).min(self.stats.max_health);
    }

    /// 피해 입음
    pub fn take_damage(&mut self, damage: u32) {
        self.stats.health = self.stats.health.saturating_sub(damage);
    }

    /// 생존 여부 확인
    pub fn is_alive(&self) -> bool {
        self.stats.health > 0
    }

    /// 경험치 추가
    pub fn add_experience(&mut self, exp: u64) {
        self.stats.experience += exp;
        // TODO: 레벨업 로직 구현
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_creation() {
        let player = Player::new("TestPlayer".to_string(), PlayerClass::Warrior);

        assert_eq!(player.name, "TestPlayer");
        assert_eq!(player.class, PlayerClass::Warrior);
        assert_eq!(player.state, PlayerState::Online);
        assert_eq!(player.position, Position::origin());
        assert_eq!(player.stats.level, 1);
        assert!(player.is_alive());
    }

    #[test]
    fn test_position_distance() {
        let pos1 = Position::new(0.0, 0.0, 0.0);
        let pos2 = Position::new(3.0, 4.0, 0.0);

        assert_eq!(pos1.distance_to(&pos2), 5.0);
    }

    #[test]
    fn test_player_combat() {
        let mut player = Player::new("Fighter".to_string(), PlayerClass::Warrior);

        // 피해 입기
        player.take_damage(30);
        assert_eq!(player.stats.health, 70);

        // 치료
        player.heal(20);
        assert_eq!(player.stats.health, 90);

        // 과도한 치료는 최대 체력을 넘지 않음
        player.heal(20);
        assert_eq!(player.stats.health, 100);
    }

    #[test]
    fn test_player_movement() {
        let mut player = Player::new("Runner".to_string(), PlayerClass::Archer);
        let new_pos = Position::new(10.0, 20.0, 5.0);

        player.move_to(new_pos);
        assert_eq!(player.position, new_pos);
    }
}
