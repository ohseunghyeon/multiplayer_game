pub mod player;
pub mod world;
pub mod items;
pub mod crafting;
pub mod building;
pub mod activities;

// 주요 구조체들을 re-export해서 사용하기 쉽게 만들기
pub use player::{Player, Position, PlayerState, PlayerClass, PlayerStats};