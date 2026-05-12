use rand::prelude::*;
use raylib::prelude::*;

const WIDTH: i32 = 1280;
const HEIGHT: i32 = 720;

fn draw_lightning(d: &mut RaylibDrawHandle, start_x: i32, end_x: i32) {
    d.draw_line(start_x, 0, end_x, HEIGHT, Color::WHITE);
}

fn main() {
    let mut rng = rand::rng();
    let start_x: i32 = rng.random_range(0..WIDTH);
    let end_x: i32 = rng.random_range(0..WIDTH);

    let (mut rl, thread) = raylib::init()
        .size(WIDTH, HEIGHT)
        .title("LIGHTNING")
        .build();

    rl.set_target_fps(60);

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);

        draw_lightning(&mut d, start_x, end_x);
    }
}
