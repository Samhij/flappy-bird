use macroquad::prelude::*;

pub struct Player {
    pub position: Vec2,
    pub velocity_y: f32,
    pub size: Vec2,
    dead: bool,
}

impl Player {
    pub fn new(start_pos: Vec2) -> Self {
        Self {
            position: start_pos,
            velocity_y: 0.0,
            size: vec2(40.0, 40.0),
            dead: false,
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

        // Simple floor check so the player doesn't fall off forever
        let floor_y = screen_height() - self.size.y;
        if self.position.y >= floor_y {
            self.position.y = floor_y;
            self.dead = true;
        }
    }

    pub fn draw(&self) {
        draw_rectangle(self.position.x, self.position.y, self.size.x, self.size.y, RED);
    }

    pub fn is_dead(&self) -> bool {
        self.dead
    }
}