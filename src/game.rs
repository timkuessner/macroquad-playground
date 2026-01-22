use macroquad::prelude::*;

pub struct Game {
    camera: Camera2D,
}

impl Game {
    pub fn new() -> Self {
        let camera = Camera2D {
            target: vec2(0.0, 0.0),
            zoom: vec2(1.0 / screen_width(), -1.0 / screen_height()),
            ..Default::default()
        };

        Self { camera }
    }

    pub fn update(&mut self, _dt: f32) {
        // camera target static for now
    }

    pub fn draw(&self) {
        set_camera(&self.camera);

        let p1 = vec2(0.0, -100.0);
        let p2 = vec2(-100.0, 100.0);
        let p3 = vec2(100.0, 100.0);

        draw_triangle(p1, p2, p3, RED);

        set_default_camera();
    }
}
