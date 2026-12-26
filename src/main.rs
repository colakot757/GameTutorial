use macroquad::prelude::*;

#[macroquad::main("GameTutorial")]
async fn main() {
    let speed = 500.0;
    rand::srand(miniquad::date::now() as u64);
    let mut squares = Vec::new();
    let mut circle = Shape {
        size: 10.0,
        speed,
        x: screen_width() / 2.0,
        y: screen_height() / 2.0,
    };
    let mut gameover = false;

    loop {
        if !gameover {
            clear_background(DARKPURPLE);
            let delta_time = get_frame_time();
            if is_key_down(KeyCode::Left) {
                circle.move_left(delta_time);
            }
            if is_key_down(KeyCode::Right) {
                circle.move_right(delta_time);
            }
            if is_key_down(KeyCode::Up) {
                circle.move_up(delta_time);
            }
            if is_key_down(KeyCode::Down) {
                circle.move_down(delta_time);
            }
            if is_key_down(KeyCode::Escape) {
                circle.x = screen_width() / 2.0;
                circle.y = screen_height() / 2.0;
            }
            circle.x = circle.x.clamp(0.0, screen_width());
            circle.y = circle.y.clamp(0.0, screen_height());

            if rand::gen_range(0, 99) >= 95 {
                let size = rand::gen_range(16.0, 64.0);
                squares.push(Shape {
                    size,
                    speed: rand::gen_range(50.0, 150.0),
                    x: rand::gen_range(size / 2.0, screen_width() - size / 2.0),
                    y: -size,
                });
            }
            for square in &mut squares {
                square.move_down(delta_time)
            }
            squares.retain(|square| square.y < screen_height() + square.size);
            for square in &squares {
                draw_rectangle(
                    square.x - square.size / 2.0,
                    square.y - square.size / 2.0,
                    square.size,
                    square.size,
                    BLACK,
                );
            }
            draw_circle(circle.x, circle.y, circle.size, ORANGE);
        }
        if squares.iter().any(|square| circle.collides_with(square)) {
            gameover = true;
        }
        if gameover && is_key_pressed(KeyCode::Space) {
            squares.clear();
            circle.x = screen_width() / 2.0;
            circle.y = screen_height() / 2.0;
            gameover = false;
        }
        if gameover {
            let text = "GAME OVER!";
            let text_dimensions = measure_text(text, None, 50, 1.0);
            draw_text(
                text,
                screen_width() / 2.0 - text_dimensions.width / 2.0,
                screen_height() / 2.0,
                50.0,
                RED,
            );
        }
        next_frame().await
    }
}

struct Shape {
    size: f32,
    speed: f32,
    x: f32,
    y: f32,
}
impl Shape {
    fn move_down(&mut self, delta_time: f32) {
        self.y += self.speed * delta_time;
    }
    fn move_up(&mut self, delta_time: f32) {
        self.y -= self.speed * delta_time;
    }
    fn move_right(&mut self, delta_time: f32) {
        self.x += self.speed * delta_time;
    }
    fn move_left(&mut self, delta_time: f32) {
        self.x -= self.speed * delta_time;
    }
    fn collides_with(&self, other: &Self) -> bool {
        self.rect().overlaps(&other.rect()) // add code here
    }
    fn rect(&self) -> Rect {
        Rect {
            x: self.x - self.size / 2.0,
            y: self.y - self.size / 2.0,
            w: self.size,
            h: self.size,
        }
    }
}
