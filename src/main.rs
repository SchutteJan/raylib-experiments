use raylib::prelude::*;

const WIDTH: i32 = 640;
const HEIGHT: i32 = 480;

struct PointScreen {
    x: i32,
    y: i32,
}

struct Point3D {
    x: f32,
    y: f32,
    z: f32,
}

fn screen(p: &Point3D) -> PointScreen {
    // Coordinates point are -1..1
    // Screen coordinates are 0..w
    // -1..1 -> 0..2 -> 0..1 -> 0..w/h

    // Project a point to screen space
    PointScreen {
        x: (((p.x / p.z + 1.0) / 2.0) * (WIDTH as f32)) as i32,
        y: ((1.0 - (p.y / p.z + 1.0) / 2.0) * (HEIGHT as f32)) as i32,
    }
}

fn draw_point(d: &mut RaylibDrawHandle, p: &Point3D) {
    let sp = screen(p);
    d.draw_pixel(sp.x, sp.y, Color::WHITE);
}

fn main() {
    let (mut rl, thread) = raylib::init().size(WIDTH, HEIGHT).title("CUBES").build();
    const FPS: i32 = 60;
    const DT: f32 = 1.0 / (FPS as f32);

    rl.set_target_fps(FPS as u32);

    let points = vec![
        // Front face
        Point3D {
            x: -0.5,
            y: -0.5,
            z: 1.0,
        },
        Point3D {
            x: -0.5,
            y: 0.5,
            z: 1.0,
        },
        Point3D {
            x: 0.5,
            y: 0.5,
            z: 1.0,
        },
        Point3D {
            x: 0.5,
            y: -0.5,
            z: 1.0,
        },
        // Back face
        Point3D {
            x: -0.5,
            y: -0.5,
            z: 2.0,
        },
        Point3D {
            x: -0.5,
            y: 0.5,
            z: 2.0,
        },
        Point3D {
            x: 0.5,
            y: 0.5,
            z: 2.0,
        },
        Point3D {
            x: 0.5,
            y: -0.5,
            z: 2.0,
        },
    ];

    // let mut dz: f32 = 0.0;

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);

        // dz += DT * 1.0;

        d.clear_background(Color::BLACK);
        // draw_point(
        //     &mut d,
        //     &Point3D {
        //         x: 0.5,
        //         y: 0.0,
        //         z: 1.0 + dz,
        //     },
        // )

        for p in &points {
            draw_point(&mut d, &p);
        }
    }
}
