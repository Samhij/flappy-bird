use crate::player::Player;
use macroquad::prelude::*;

pub struct Pipe {
    pub position: Vec2,
    pub width: f32,
    pub passed: bool,
    pub gap: f32,
    spritesheet: Texture2D,
}

impl Pipe {
    pub fn new(start_pos: Vec2, spritesheet: Texture2D) -> Self {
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
            spritesheet
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.position.x -= 200.0 * dt;
    }

    pub fn draw(&self) {
        let scale = self.width / 26.0;
        let cap_h = 12.0 * scale;

        let upper_shaft = Rect::new(56.0, 323.0, 26.0, 148.0);
        let upper_cap = Rect::new(56.0, 471.0, 26.0, 12.0);
        let lower_cap = Rect::new(84.0, 323.0, 26.0, 12.0);
        let lower_shaft = Rect::new(84.0, 335.0, 26.0, 148.0);

        let shaft_h = self.position.y - cap_h;

        draw_texture_ex(
            &self.spritesheet,
            self.position.x,
            0.0,
            WHITE,
            DrawTextureParams {
                source: Some(upper_shaft),
                dest_size: Some(vec2(self.width, shaft_h)),
                ..Default::default()
            },
        );

        draw_texture_ex(
            &self.spritesheet,
            self.position.x,
            self.position.y - cap_h,
            WHITE,
            DrawTextureParams {
                source: Some(upper_cap),
                dest_size: Some(vec2(self.width, cap_h)),
                ..Default::default()
            },
        );

        let lower_y = self.position.y + self.gap;

        draw_texture_ex(
            &self.spritesheet,
            self.position.x,
            lower_y,
            WHITE,
            DrawTextureParams {
                source: Some(lower_cap),
                dest_size: Some(vec2(self.width, cap_h)),
                ..Default::default()
            },
        );

        draw_texture_ex(
            &self.spritesheet,
            self.position.x,
            lower_y + cap_h,
            WHITE,
            DrawTextureParams {
                source: Some(lower_shaft),
                dest_size: Some(vec2(self.width, screen_height() - lower_y - cap_h)),
                ..Default::default()
            },
        );
    }

    pub fn is_offscreen(&self) -> bool {
        self.position.x + self.width < 0.0
    }

    pub fn check_passed(&self, player: &Player) -> bool {
        player.position.x >= self.position.x
    }

    pub fn collides_with(&self, player: &Player) -> bool {
        let player_rect = Rect::new(
            player.position.x,
            player.position.y,
            player.size.x,
            player.size.y,
        );

        let upper = Rect::new(self.position.x, 0.0, self.width, self.position.y);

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
