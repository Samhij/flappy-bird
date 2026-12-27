use macroquad::prelude::*;
use crate::player::Player;

pub struct Pipe {
    pub position: Vec2,
    pub width: f32,
    pub passed: bool,
    pub gap: f32,
}

impl Pipe {
    pub fn new(start_pos: Vec2) -> Self {
        let gap = 200.0;
        let margin = 50.0;

        Self {
            position: Vec2::new(
                start_pos.x,
                rand::gen_range(margin, screen_height() - gap - margin),
            ),
            width: 60.0,
            passed: false,
            gap,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.position.x -= 200.0 * dt;
    }

    pub fn draw(&self) {
        // Upper pipe: from the top of the screen down to the gap
        draw_rectangle(
            self.position.x,
            0.0,
            self.width,
            self.position.y,
            GREEN,
        );

        // Lower pipe: from below the gap down to the bottom of the screen
        let lower_y = self.position.y + self.gap;
        draw_rectangle(
            self.position.x,
            lower_y,
            self.width,
            screen_height() - lower_y,
            GREEN,
        );
    }

    pub fn is_offscreen(&self) -> bool {
        self.position.x + self.width < 0.0
    }

    pub fn check_passed(&self, player: &Player) -> bool {
        player.position.x >= self.position.x
    }

    pub fn collides_with(&self, player: &Player) -> bool {
        let player_rect = Rect::new(player.position.x, player.position.y, player.size.x, player.size.y);

        let upper = Rect::new(
            self.position.x,
            0.0,
            self.width,
            self.position.y,
        );

        let lower_y = self.position.y + self.gap;
        let lower = Rect::new(
            self.position.x,
            lower_y,
            self.width,
            screen_height() - lower_y,
        );

        player_rect.overlaps(&upper) || player_rect.overlaps(&lower)
    }
}