pub mod pipe;
mod player;
mod game_state;

use macroquad::prelude::*;
use crate::game_state::GameState;
use crate::pipe::Pipe;

#[macroquad::main("Flappy Bird")]
async fn main() {
    rand::srand(miniquad::date::now() as u64);
    set_pc_assets_folder("assets");

    let mut state = GameState::new().await;

    loop {
        let dt = get_frame_time();

        update(&mut state, dt).await;
        draw(&state);

        next_frame().await;
    }
}

async fn update(state: &mut GameState, dt: f32) {
    if state.game_over {
        if is_key_pressed(KeyCode::R) {
            state.reset().await;
        }
        return;
    }

    state.player.update(dt, state.gravity, state.jump_impulse);

    for pipe in &mut state.pipes {
        pipe.update(dt);

        if pipe.check_passed(&state.player) && !pipe.passed {
            pipe.passed = true;
            state.score += 1;
        }

        if pipe.collides_with(&state.player) {
            state.game_over = true;
        }
    }

    state.pipes.retain(|pipe| !pipe.is_offscreen());

    state.spawn_timer += dt;
    if state.spawn_timer >= state.spawn_interval {
        state.spawn_timer -= state.spawn_interval;
        state.pipes.push(Pipe::new(vec2(screen_width(), 0.0), state.spritesheet.clone()));
    }

    if state.player.is_dead() {
        state.game_over = true;
    }
}

fn draw(state: &GameState) {
    clear_background(SKYBLUE);

    state.player.draw();
    for pipe in &state.pipes {
        pipe.draw();
    }

    draw_text(format!("Score: {}", state.score), 20.0, 36.0, 32.0, WHITE);

    draw_text(
        format!("Pipes: {}", state.pipes.len()),
        20.0,
        80.0,
        32.0,
        WHITE,
    );

    if state.game_over {
        draw_text("Game Over - Press R to restart", 20.0, 120.0, 32.0, RED);
    }
}