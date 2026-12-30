use crate::pipe::Pipe;
use crate::player::Player;
use macroquad::prelude::*;
use crate::background::Background;

const SPAWN_INTERVAL: f32 = 3.0;
const SCROLL_SPEED: f32 = 200.0;

#[derive(Clone)]
struct Assets {
    spritesheet: Texture2D,
}

impl Assets {
    async fn load() -> Self {
        let spritesheet = load_texture("spritesheet.png").await.unwrap();
        spritesheet.set_filter(FilterMode::Nearest);
        Self { spritesheet }
    }
}

pub struct GameState {
    player: Player,
    background: Background,
    pipes: Vec<Pipe>,
    score: u32,
    game_over: bool,
    spawn_timer: f32,
    assets: Assets,
}

impl GameState {
    pub async fn new() -> Self {
        Self::from_assets(Assets::load().await)
    }

    fn from_assets(assets: Assets) -> Self {
        Self {
            player: Player::new(vec2(120.0, 200.0), assets.spritesheet.clone()),
            background: Background::new(assets.spritesheet.clone()),
            pipes: Vec::new(),
            score: 0,
            game_over: false,
            spawn_timer: 1.5,
            assets,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::from_assets(self.assets.clone());
    }

    pub async fn update(&mut self, dt: f32) {
        // Check if dead and pause game if true
        if self.player.is_dead() {
            self.game_over = true;
        }

        if self.game_over {
            if is_key_pressed(KeyCode::R) {
                self.reset();
            }
            return;
        }

        // Update player and background
        self.player.update(dt);
        self.background.update(dt, 210.0);

        // Update pipes
        self.pipes.retain(|pipe| !pipe.is_offscreen());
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

        // Spawn pipes
        self.spawn_timer += dt;
        if self.spawn_timer >= SPAWN_INTERVAL {
            self.spawn_timer -= SPAWN_INTERVAL;
            self.pipes.push(Pipe::new(vec2(screen_width(), 0.0), self.assets.spritesheet.clone()));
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
}
