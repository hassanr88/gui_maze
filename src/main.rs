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
        window_width: 900,
        window_height: 900,
        fullscreen: false,
        high_dpi: false,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut best_time = 0;
    let mut money = 0;

    loop {
        screen3::run(best_time).await;
        (money, best_time) = screen1::run(money, best_time).await;
    }
}
