use macroquad::prelude::*;

pub struct Background {
    offset: f32,
    spritesheet: Texture2D,
}

impl Background {
    pub fn new(spritesheet: Texture2D) -> Self {
        Self { offset: 0.0, spritesheet }
    }

    pub fn update(&mut self, dt: f32, speed: f32) {
        let tile_w = self.sky_tile_width();
        self.offset = (self.offset + speed * dt) % tile_w;
    }

    pub fn draw(&self) {
        self.draw_sky();
        self.draw_ground();
    }

    fn sky_tile_width(&self) -> f32 {
        144.0 * (screen_height() / 256.0)
    }

    fn draw_sky(&self) {
        let dest_h = screen_height();
        let dest_w = self.sky_tile_width();
        let mut x = -self.offset;

        while x < screen_width() {
            draw_texture_ex(
                &self.spritesheet,
                x,
                0.0,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(0.0, 0.0, 144.0, 256.0)),
                    dest_size: Some(vec2(dest_w, dest_h)),
                    ..Default::default()
                },
            );
            x += dest_w;
        }
    }

    fn draw_ground(&self) {
        // Match pipe speed so the floor and obstacles feel locked together
        let scale = 56.0; // tune so the strip sites nicely at the bottom
        let dest_h = scale;
        let dest_w = 168.0 * (dest_h / 56.0);
        let y = screen_height() - dest_h;
        let mut x = -self.offset;

        while x < screen_width() {
            draw_texture_ex(
                &self.spritesheet,
                x,
                y,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(292.0, 0.0, 168.0, 56.0)),
                    dest_size: Some(vec2(dest_w, dest_h)),
                    ..Default::default()
                },
            );
            x += dest_w;
        }
    }
}