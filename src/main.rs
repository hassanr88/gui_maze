/*
By: Hassan Rana
Date: 2026-12-02
Program Details: Pacman game where you can strafe and juke the ghosts and its more fun. There is a shop to purchase upgrades, coin to collect to gain money, and a survival timer. 
Ghosts can phase through walls like they're meant to. 
There is a best score timer, a start screen, a shop screen, and a game screen. 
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
    rand::srand(miniquad::date::now() as u64);
    let mut current_screen = "screen3".to_string();
    let mut last_switch = get_time() - 0.02;

    //money, best time, lives, seconds survived, orange ghost's target coin.
    let mut stats: [usize; 5] = [0, 0, 1, 0, 0];
    let mut positions = [vec2(0.0, 0.0); 7]; // contains all positions + the pos of the blue and pink ghost random destinations. 
    //I used .x and .y in the code instead of indexing because its easier to read.
    let mut coin_collected = [false; 8];
    let mut player_image = "assets/pac-man.png".to_string();
    //smaller size, double points, out of stamina.
    let mut flags = [false; 3];
    //survival timer, ghost speed, stamina, protection timer.
    let mut round_values = [0.0, 90.0, 5.0, 0.0];

    loop {
        if get_time() - last_switch > 0.01 {
            current_screen = match current_screen.as_str() {
                "screen1" => screen1::run(
                    &mut stats, &mut positions, &mut coin_collected,
                    &mut player_image, &mut flags, &mut round_values
                ).await,
                "screen2" => screen2::run(&mut stats, &mut flags).await,
                "screen3" => { // resets the game for the next round. resets all stats and positions
                    stats = [stats[0], stats[1], 1, 0, 0];
                    coin_collected = [false; 8];
                    flags = [false; 3];
                    round_values = [0.0, 90.0, 5.0, 0.0];
                    player_image = "assets/pac-man.png".to_string();
                    positions[0] = vec2(0.0, 416.0);
                    positions[1] = vec2(382.0, 332.0);
                    positions[2] = vec2(671.0, 416.0);
                    positions[3] = vec2(189.0, 163.0);
                    positions[4] = vec2(575.0, 500.0);
                    //rand pos for blue and pink ghosts
                    positions[5] = vec2(rand::gen_range(0.0, 860.0), rand::gen_range(0.0, 860.0));
                    positions[6] = vec2(rand::gen_range(0.0, 860.0), rand::gen_range(0.0, 860.0));
                    screen3::run(stats[1]).await
                }
                _ => break,
            };
            last_switch = get_time();
        }
        next_frame().await;
    }
}
