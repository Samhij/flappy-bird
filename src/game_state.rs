use macroquad::prelude::*;
use crate::pipe::Pipe;
use crate::player::Player;

pub struct GameState {
    pub player: Player,
    pub score: u32,
    pub game_over: bool,
    pub gravity: f32,
    pub jump_impulse: f32,
    pub spawn_timer: f32,
    pub spawn_interval: f32,
    pub pipes: Vec<Pipe>,
}

impl GameState {
    pub fn new() -> Self {
        Self {
            player: Player::new(vec2(120.0, 200.0)),
            score: 0,
            game_over: false,
            gravity: 1400.0,
            jump_impulse: -480.0,
            spawn_timer: 1.5,
            spawn_interval: 3.0,
            pipes: Vec::new(),
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }
}