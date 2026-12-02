/*
By: Hassan Rana
Date: 2026-12-02
Program Details:
*/

mod ui;
mod utils;

use crate::utils::collision::check_collision;
use crate::ui::still_image::StillImage;
use crate::utils::preload_image::TextureManager;
use macroquad::prelude::*;

/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "PACMAN!".to_string(),
        window_width: 1000,
        window_height: 1000,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let tm = TextureManager::new();
    tm.preload_all(&["assets/pac-man.png", "assets/maze.png", "assets/pac-man-left.png", "assets/pac-man-down.png", "assets/pac-man-up.png"]).await;
    let mut img = StillImage::from_preload(tm.get_preload("assets/pac-man.png").unwrap(), 40.0, 40.0, -10.0, 458.0, true, 1.0);
    let img2 = StillImage::from_preload(tm.get_preload("assets/maze.png").unwrap(), 1000.0, 1000.0, 0.0, 0.0, true, 1.0);
    // Speed of movement in pixels per second
    const MOVE_SPEED: f32 = 200.0;

    loop {
        clear_background(BLACK);

        // Direction to move in
        let mut move_dir = vec2(0.0, 0.0);

        // Keyboard input
        if is_key_down(KeyCode::Right) {
            move_dir.x += 1.0;
            img.set_preload(tm.get_preload("assets/pac-man.png").unwrap());
        }
        if is_key_down(KeyCode::Left) {
            move_dir.x -= 1.0;
            img.set_preload(tm.get_preload("assets/pac-man-left.png").unwrap());
        }
        if is_key_down(KeyCode::Down) {
            move_dir.y += 1.0;
            img.set_preload(tm.get_preload("assets/pac-man-down.png").unwrap());
        }
        if is_key_down(KeyCode::Up) {
            move_dir.y -= 1.0;
            img.set_preload(tm.get_preload("assets/pac-man-up.png").unwrap());
        }

        // Normalize the movement to prevent faster diagonal movement
        if move_dir.length() > 0.0 {
            move_dir = move_dir.normalize();
        }

        // Apply movement based on frame time
        let movement = move_dir * MOVE_SPEED * get_frame_time();

        // Save old position in case of collision
        let old_pos = img.pos();

        // Move X first
        if movement.x != 0.0 {
            img.set_x(img.get_x() + movement.x);
            if check_collision(&img, &img2, 1) {
               img.set_x(old_pos.x); // Undo if collision happens
            }
            if img.get_x() >= 1000.0 {
                img.set_x(-60.0);
            }
            else if img.get_x() <= -60.0 {
                img.set_x(1000.0);
            }
        }

        // Move Y next
        if movement.y != 0.0 {
            img.set_y(img.get_y() + movement.y);
            if check_collision(&img, &img2, 1) {
                img.set_y(old_pos.y); // Undo if collision happens
            }
        }
        img2.draw();
        img.draw();
        next_frame().await;
    }
}
