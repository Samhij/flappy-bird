use crate::pipe::Pipe;
use crate::player::Player;
use macroquad::prelude::*;

pub struct GameState {
    pub player: Player,
    pub score: u32,
    pub game_over: bool,
    pub gravity: f32,
    pub jump_impulse: f32,
    pub spawn_timer: f32,
    pub spawn_interval: f32,
    pub pipes: Vec<Pipe>,
    pub spritesheet: Texture2D,
}

impl GameState {
    pub async fn new() -> Self {
        let spritesheet = load_texture("spritesheet.png").await.unwrap();
        spritesheet.set_filter(FilterMode::Nearest);

        Self {
            player: Player::new(vec2(120.0, 200.0), spritesheet.clone()),
            score: 0,
            game_over: false,
            gravity: 1400.0,
            jump_impulse: -480.0,
            spawn_timer: 1.5,
            spawn_interval: 3.0,
            pipes: Vec::new(),
            spritesheet,
        }
    }

    pub async fn reset(&mut self) {
        *self = Self::new().await;
    }
}
