/*
By: Hassan Rana
Date: 2026-12-02
Program Details: Pacman game where you can strafe and juke the ghosts and its more fun. 
*/

mod ui;
mod utils;

mod screen1;
mod screen2;
mod screen3;
use macroquad::prelude::*;

/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "PACMAN!".to_string(),
        window_width: 1000,
        window_height: 1100,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut current_screen = "screen3".to_string();
    let mut last_switch = get_time() - 0.02;
    let mut money = 0;
    loop {
        if get_time() - last_switch > 0.01 {
            (current_screen, money) = match current_screen.as_str() {
                "screen1" => screen1::run(money).await,
                "screen2" => screen2::run(money).await,
                "screen3" => screen3::run(money).await,
                _ => break,
            };
            last_switch = get_time();
        }
        next_frame().await;
    }
}