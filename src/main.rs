use macroquad::prelude::*;

mod game;
use game::Game;

#[macroquad::main("My game")]
async fn main() {
    let mut game = Game::new();

    loop {
        let dt = get_frame_time();

        game.update(dt);

        clear_background(BLACK);
        game.draw();

        next_frame().await;
    }
}