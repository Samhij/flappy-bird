use macroquad::prelude::*;

pub struct Player {
    pub position: Vec2,
    pub velocity_y: f32,
    pub size: Vec2,
    dead: bool,
    spritesheet: Texture2D,
    rotation: f32,
}

impl Player {
    pub fn new(start_pos: Vec2, spritesheet: Texture2D) -> Self {
        Self {
            position: start_pos,
            velocity_y: 0.0,
            size: vec2(40.0, 40.0),
            dead: false,
            spritesheet,
            rotation: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32, gravity: f32, jump_impulse: f32) {
        if self.dead {
            return;
        }

        if is_key_pressed(KeyCode::Space) || is_mouse_button_pressed(MouseButton::Left) {
            self.velocity_y = jump_impulse;
        }

        self.velocity_y += gravity * dt;
        self.position.y += self.velocity_y * dt;

        let target = (self.velocity_y / 500.0).clamp(-0.45, 1.2);
        let follow = 8.0;
        self.rotation += (target - self.rotation) * (follow * dt).min(1.0);

        // Simple floor check so the player doesn't fall off forever
        let floor_y = screen_height() - self.size.y;
        if self.position.y >= floor_y {
            self.position.y = floor_y;
            self.dead = true;
        }
    }

    pub fn draw(&self) {
        draw_texture_ex(
            &self.spritesheet,
            self.position.x,
            self.position.y,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(3.0, 491.0, 17.0, 12.0)),
                dest_size: Some(vec2(68.0, 48.0)),
                rotation: self.rotation,
                flip_x: false,
                flip_y: false,
                ..Default::default()
            },
        );
    }

    pub fn is_dead(&self) -> bool {
        self.dead
    }
}