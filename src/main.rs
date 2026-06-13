use macroquad::prelude::*;
use std::fmt;

struct Player {
    pos: Vec2,
    speed: f32,
}

impl Player {
    fn new() -> Self {
        Self {
            pos: (960.0, 800.0).into(),
            speed: 2.0,
        }
    }
}

struct Car {
    pos: Vec2,
    speed: f32,
}

impl Car {
    fn new() -> Self {
        Self {
            pos: (500.0, 540.0).into(),
            speed: 10.0,
        }
    }
}

#[macroquad::main("magame")]
async fn main() {
    let mut count = 0.0;
    let mut p = Player::new();
    let mut c: Vec<Car> = Vec::new();
    c.push(Car {
        pos: Vec2::new(500.0, 400.0),
        speed: rand::gen_range(5.0, 8.0),
    });
    c.push(Car {
        pos: Vec2::new(500.0, 200.0),
        speed: rand::gen_range(5.0, 8.0),
    });

    c.push(Car {
        pos: Vec2::new(500.0, 600.0),
        speed: rand::gen_range(5.0, 8.0),
    });

    loop {
        clear_background(BLACK);
        count += 1.0;
        if count > rand::gen_range(150.0, 250.0) {
            count = 1.0;
        }
        let player_hitbox = Rect::new(p.pos.x, p.pos.y, 20.0, 40.0);

        if count > 70.0 {
            if is_key_down(KeyCode::W) {
                p.pos.y -= p.speed
            }
            if is_key_down(KeyCode::S) {
                p.pos.y += p.speed
            }
            if is_key_down(KeyCode::D) {
                p.pos.x += p.speed
            }

            if is_key_down(KeyCode::A) {
                p.pos.x -= p.speed
            }
        }

        if p.pos.x > screen_width() {
            p.pos.x = screen_width()
        }
        if p.pos.x < 0.0 {
            p.pos.x = 0.0
        }

        if p.pos.y > screen_height() {
            p.pos.y = screen_height()
        }

        if p.pos.y < 0.0 {
            p.pos.y = 0.0
        }

        // Car stuff
        for car in &mut c {
            car.pos.x += car.speed;
            let car_hitbox = Rect::new(car.pos.x, car.pos.y, 50.0, 30.0);
            draw_rectangle(car.pos.x, car.pos.y, 50.0, 30.0, BLUE);
            if player_hitbox.overlaps(&car_hitbox) {
                p.pos.y = 800.0;
            }
            if car.pos.x > screen_width() && count > rand::gen_range(100.0, 150.0) {
                car.pos.x = 0.0;
                car.speed = rand::gen_range(5.0, 10.0);
            }
            if car.pos.y > screen_height() {
                car.pos.y = 1000.0;
            }
        }

        let counts = format!("{}", count);
        draw_rectangle(p.pos.x, p.pos.y, 20.0, 40.0, RED);
        draw_text(counts, 960.0, 540.0, 20.0, RED);

        next_frame().await;
    }
}
