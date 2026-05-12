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

fn rotate_y(p: &Point3D, angle: f32, cx: f32, cz: f32) -> Point3D {
    let dx = p.x - cx;
    let dz = p.z - cz;
    Point3D {
        x: cx + dx * angle.cos() - dz * angle.sin(),
        y: p.y,
        z: cz + dx * angle.sin() + dz * angle.cos(),
    }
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

// fn draw_point(d: &mut RaylibDrawHandle, p: &Point3D) {
//     let sp = screen(p);
//     d.draw_pixel(sp.x, sp.y, Color::WHITE);
// }

fn draw_line(d: &mut RaylibDrawHandle, p1: &Point3D, p2: &Point3D) {
    let sp1 = screen(p1);
    let sp2 = screen(p2);
    d.draw_line(sp1.x, sp1.y, sp2.x, sp2.y, Color::WHITE);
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

    let faces = vec![
        vec![0, 1, 2, 3], // Front face
        vec![4, 5, 6, 7], // Back face
        vec![0, 4],
        vec![1, 5],
        vec![2, 6],
        vec![3, 7],
    ];

    let mut angle: f32 = 0.0;

    while !rl.window_should_close() {
        if rl.is_key_pressed(KeyboardKey::KEY_Q) {
            break;
        }
        let mut d = rl.begin_drawing(&thread);

        angle += DT * 1.0;

        let rotated: Vec<Point3D> = points
            .iter()
            .map(|p| rotate_y(p, angle, 0.0, 1.5))
            .collect();

        d.clear_background(Color::BLACK);

        for f in &faces {
            for i in 0..f.len() {
                draw_line(&mut d, &rotated[f[i]], &rotated[f[(i + 1) % f.len()]]);
            }
        }
    }
}
