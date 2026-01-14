use vexide::prelude::*;
use vexide::color::Color;
use vexide::display::{Circle, Rect, RenderMode, TouchState};
use std::time::Duration;

const HRES: i16 = 480;
const VRES: i16 = 238;

struct Ball {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    radius: f32,
}

struct Paddle {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

#[vexide::main]
async fn main(peripherals: Peripherals) {
    let mut display = peripherals.display;
    display.set_render_mode(RenderMode::DoubleBuffered);

    let mut ball = Ball {
        x: 240.0,
        y: 135.0,
        vx: 2.0,
        vy: 1.5,
        radius: 5.0,
    };

    let mut left_paddle = Paddle {
        x: 10.0,
        y: 110.0,
        width: 10.0,
        height: 50.0,
    };

    let mut right_paddle = Paddle {
        x: 460.0,
        y: 110.0,
        width: 10.0,
        height: 50.0,
    };

    display.fill(&Rect::new([0, 0], [HRES, VRES]), Color::BLACK);

    loop {
        let touch = display.touch_status();
        if touch.state != TouchState::Released {
            let touch_y = touch.point.y as f32;
            
            if touch.point.x < HRES as i16 / 2 {
                left_paddle.y = (touch_y - left_paddle.height / 2.0).max(0.0).min(VRES as f32 - left_paddle.height);
            } else {
                right_paddle.y = (touch_y - right_paddle.height / 2.0).max(0.0).min(VRES as f32 - right_paddle.height);
            }
        }

        ball.x += ball.vx;
        ball.y += ball.vy;

        if ball.y - ball.radius < 0.0 || ball.y + ball.radius > VRES as f32 {
            ball.vy = -ball.vy;
        }

        if ball.x - ball.radius < left_paddle.x + left_paddle.width
            && ball.x + ball.radius > left_paddle.x
            && ball.y - ball.radius < left_paddle.y + left_paddle.height
            && ball.y + ball.radius > left_paddle.y
        {
            ball.vx = -ball.vx;
        }
        if ball.x - ball.radius < right_paddle.x + right_paddle.width
            && ball.x + ball.radius > right_paddle.x
            && ball.y - ball.radius < right_paddle.y + right_paddle.height
            && ball.y + ball.radius > right_paddle.y
        {
            ball.vx = -ball.vx;
        }

        if ball.x < 0.0 || ball.x > HRES as f32 {
            ball.x = 240.0;
            ball.y = 135.0;
        }

        display.fill(
            &Rect::new(
                [left_paddle.x as i16, left_paddle.y as i16],
                [(left_paddle.x + left_paddle.width) as i16, (left_paddle.y + left_paddle.height) as i16],
            ),
            Color::WHITE,
        );

        display.fill(
            &Rect::new(
                [right_paddle.x as i16, right_paddle.y as i16],
                [(right_paddle.x + right_paddle.width) as i16, (right_paddle.y + right_paddle.height) as i16],
            ),
            Color::WHITE,
        );

        let circle = Circle::new([ball.x as i16, ball.y as i16], ball.radius as u16);
        display.fill(&circle, Color::WHITE);

        display.render();
        sleep(Duration::from_millis(10)).await;

        display.fill(&Rect::new([0, 0], [HRES, VRES]), Color::BLACK);
    }
}
