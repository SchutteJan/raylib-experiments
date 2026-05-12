use rand::prelude::*;
use raylib::prelude::*;

const WIDTH: i32 = 720;
const HEIGHT: i32 = 720;

const GENERATIONS: u32 = 6;
const INITIAL_OFFSET: f32 = 180.0;
const BRANCH_CHANCE: f32 = 0.7;
const BRANCH_LENGTH_SCALE: f32 = 0.7;
const BRANCH_MAX_ANGLE: f32 = 0.5;
const BRANCH_INTENSITY_FALLOFF: f32 = 0.6;

struct Segment {
    start: Vector2,
    end: Vector2,
    intensity: f32,
}

// Algorithm described in
// https://web.archive.org/web/20190816102613/http://drilian.com/2009/02/25/lightning-bolts/
fn generate_lightning(rng: &mut impl Rng) -> Vec<Segment> {
    let start = Vector2::new(rng.random_range(0..WIDTH) as f32, 0.0);
    let end = Vector2::new(rng.random_range(0..WIDTH) as f32, HEIGHT as f32);
    let mut segments = vec![Segment {
        start,
        end,
        intensity: 1.0,
    }];
    let mut offset_amount = INITIAL_OFFSET;

    for _ in 0..GENERATIONS {
        let current = std::mem::take(&mut segments);
        for seg in current {
            let dir = seg.end - seg.start;
            let len = (dir.x * dir.x + dir.y * dir.y).sqrt();
            let perp = Vector2::new(-dir.y / len, dir.x / len);

            let mid = (seg.start + seg.end) * 0.5;
            let off = rng.random_range(-offset_amount..offset_amount);
            let mid_offset = mid + perp * off;

            segments.push(Segment {
                start: seg.start,
                end: mid_offset,
                intensity: seg.intensity,
            });
            segments.push(Segment {
                start: mid_offset,
                end: seg.end,
                intensity: seg.intensity,
            });

            // Occasionally fork a branch off the main bolt that continues roughly
            // in the first half's direction.
            if seg.intensity >= 1.0 && rng.random::<f32>() < BRANCH_CHANCE {
                let half_dir = mid_offset - seg.start;
                let angle = rng.random_range(-BRANCH_MAX_ANGLE..BRANCH_MAX_ANGLE);
                let (sin, cos) = angle.sin_cos();
                let rotated = Vector2::new(
                    half_dir.x * cos - half_dir.y * sin,
                    half_dir.x * sin + half_dir.y * cos,
                ) * BRANCH_LENGTH_SCALE;
                segments.push(Segment {
                    start: mid_offset,
                    end: mid_offset + rotated,
                    intensity: seg.intensity * BRANCH_INTENSITY_FALLOFF,
                });
            }
        }
        offset_amount *= 0.5;
    }

    segments
}

fn draw_lightning(d: &mut RaylibDrawHandle, segments: &[Segment]) {
    for seg in segments {
        let alpha = (seg.intensity * 255.0) as u8;
        let color = Color::new(200, 220, 255, alpha);
        d.draw_line_ex(seg.start, seg.end, 2.0, color);
    }
}

fn main() {
    let mut rng = rand::rng();

    let (mut rl, thread) = raylib::init()
        .size(WIDTH, HEIGHT)
        .title("LIGHTNING")
        .build();

    rl.set_target_fps(30);

    let mut segments = generate_lightning(&mut rng);

    while !rl.window_should_close() {
        if rl.is_key_pressed(KeyboardKey::KEY_Q) {
            break;
        }
        if rl.is_key_pressed(KeyboardKey::KEY_F) {
            segments = generate_lightning(&mut rng);
        }

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        d.draw_text("press f for new bolt", 0, 0, 18, Color::WHITE);
        draw_lightning(&mut d, &segments);
    }
}
