use bevy::ecs::resource::Resource;

mod internal;

pub use internal::{LOBBY_CODES, random_lobby_code};

#[derive(Debug, Clone, Resource)]
pub struct LobbyInfo {
    pub code: String,
    pub player_count: usize,
}

impl LobbyInfo {
    pub fn new(code: String, player_count: usize) -> Self {
        Self { code, player_count }
    }
}

#[derive(Debug, Clone, Copy, Resource)]
pub struct Seat(pub usize);

impl Seat {
    pub fn new(seat: usize) -> Self {
        Self(seat)
    }

    pub fn get(&self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, Resource)]
pub struct PlayerNames(pub Vec<String>);

impl PlayerNames {
    pub fn new(names: Vec<String>) -> Self {
        Self(names)
    }
}
