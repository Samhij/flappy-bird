use crate::pipe::Pipe;
use crate::player::Player;
use macroquad::prelude::*;
use crate::background::Background;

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
    pub background: Background,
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
            spritesheet: spritesheet.clone(),
            background: Background::new(spritesheet.clone()),
        }
    }

    pub async fn update(&mut self, dt: f32) {
        if self.game_over {
            if is_key_pressed(KeyCode::R) {
                self.reset().await;
            }
            return;
        }

        self.player.update(dt, self.gravity, self.jump_impulse);
        self.background.update(dt, 200.0);

        for pipe in &mut self.pipes {
            pipe.update(dt);

            if pipe.check_passed(&self.player) && !pipe.passed {
                pipe.passed = true;
                self.score += 1;
            }

            if pipe.collides_with(&self.player) {
                self.game_over = true;
            }
        }

        self.pipes.retain(|pipe| !pipe.is_offscreen());

        self.spawn_timer += dt;
        if self.spawn_timer >= self.spawn_interval {
            self.spawn_timer -= self.spawn_interval;
            self.pipes.push(Pipe::new(vec2(screen_width(), 0.0), self.spritesheet.clone()));
        }

        if self.player.is_dead() {
            self.game_over = true;
        }
    }

    pub fn draw(&self) {
        clear_background(SKYBLUE);
        self.background.draw();

        self.player.draw();
        for pipe in &self.pipes {
            pipe.draw();
        }

        draw_text(format!("Score: {}", self.score), 20.0, 36.0, 32.0, WHITE);

        if self.game_over {
            draw_text("Game Over - Press R to restart", 20.0, 80.0, 32.0, RED);
        }
    }

    pub async fn reset(&mut self) {
        *self = Self::new().await;
    }
}
