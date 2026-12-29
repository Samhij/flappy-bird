mod pipe;
mod player;
mod game_state;
mod background;

use macroquad::prelude::*;
use crate::game_state::GameState;

#[macroquad::main("Flappy Bird")]
async fn main() {
    rand::srand(miniquad::date::now() as u64);
    set_pc_assets_folder("assets");

    let mut state = GameState::new().await;

    loop {
        let dt = get_frame_time();

        state.update(dt).await;
        state.draw();

        next_frame().await;
    }
}