use macroquad::prelude::*;

use crate::ui::grid::draw_grid;
use crate::ui::label::Label;
use crate::ui::still_image::StillImage;
use crate::utils::collision::check_collision;
use crate::utils::preload_image::TextureManager;
use miniquad::date;

fn chase(enemies: &mut Vec<StillImage>, speed: f32, player: &StillImage) {
    let smooth_movement = get_frame_time();

    for enemy in enemies.iter_mut() { // .iter_mut() basically iterates through it just like .iter() but it works for mutable references 

        // move horizontally towards le player
        if enemy.get_x() < player.get_x() {
            enemy.set_x(enemy.get_x() + speed * smooth_movement);
        } else if enemy.get_x() > player.get_x() {
            enemy.set_x(enemy.get_x() - speed * smooth_movement);
        }

        //move vertically towards the player
        if enemy.get_y() < player.get_y() {
            enemy.set_y(enemy.get_y() + speed * smooth_movement);
        } else if enemy.get_y() > player.get_y() {
            enemy.set_y(enemy.get_y() - speed * smooth_movement);
        }
    }
}



pub async fn run(mut money: i32) -> (String, i32) {
    let tm = TextureManager::new();
    tm.preload_all(&[
        "assets/pac-man.png",
        "assets/maze.png",
        "assets/pac-man-left.png",
        "assets/pac-man-down.png",
        "assets/pac-man-up.png",
        "assets/coin.png",
        "assets/pink_ghost.png",
        "assets/red_ghost.png",
        "assets/blue_ghost.png",
        "assets/orange_ghost.png",
    ])
    .await;
    let mut img = StillImage::from_preload(tm.get_preload("assets/pac-man.png").unwrap(), 40.0, 40.0, -10.0, 568.0, true, 1.0);
    let img2 = StillImage::from_preload(tm.get_preload("assets/maze.png").unwrap(), 1500.0, 1200.0, 0.0, 0.0, true, 1.0);
    let mut coins_gone = 0;
    let mut coins: Vec<StillImage> = vec![
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 500.0, 450.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 500.0, 700.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 950.0, 450.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 950.0, 700.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 325.0, 200.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 325.0, 1000.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 1135.0, 200.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 1135.0, 1000.0, true, 1.0),
    ];
    let mut enemies: Vec<StillImage> = vec! [
        StillImage::from_preload(tm.get_preload("assets/orange_ghost.png").unwrap(), 50.0, 50.0, 400.0, 450.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/blue_ghost.png").unwrap(), 50.0, 50.0, 450.0, 450.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/red_ghost.png").unwrap(), 50.0, 50.0, 500.0, 450.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/pink_ghost.png").unwrap(), 50.0, 50.0, 550.0, 450.0, true, 1.0),
    ];
    let mut lbl_settings_info = Label::new("Press E to open the shop", 50.0, 1250.0, 30);
    lbl_settings_info.with_colors(WHITE, Some(DARKGRAY));

    // Speed of movement in pixels per second
    const MOVE_SPEED: f32 = 200.0;

    loop {
        clear_background(BLACK);
        draw_grid(50.0, BROWN);
        chase(&mut enemies, 120.0, &img);

        // Direction to move in
        let mut move_dir = vec2(0.0, 0.0);

        // Keyboard input
        if is_key_down(KeyCode::D) {
            move_dir.x += 1.0;
            img.set_preload(tm.get_preload("assets/pac-man.png").unwrap());
        }
        if is_key_down(KeyCode::A) {
            move_dir.x -= 1.0;
            img.set_preload(tm.get_preload("assets/pac-man-left.png").unwrap());
        }
        if is_key_down(KeyCode::S) {
            move_dir.y += 1.0;
            img.set_preload(tm.get_preload("assets/pac-man-down.png").unwrap());
        }
        if is_key_down(KeyCode::W) {
            move_dir.y -= 1.0;
            img.set_preload(tm.get_preload("assets/pac-man-up.png").unwrap());
        }
        if is_key_pressed(KeyCode::E) {
            return ("screen2".to_string(), money);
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
            if img.get_x() >= 1500.0 {
                img.set_x(-60.0);
            } else if img.get_x() <= -60.0 {
                img.set_x(1500.0);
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
        for i in 0..coins.len() {
            coins[i].draw();
            if check_collision(&img, &coins[i], 2) {
                let target_x = coins[i].get_x();
                coins[i].set_x(target_x + 3000.0);
                money += 100;
                coins_gone+=1;
                if coins_gone >= 8 {
                    for i in 0..8 {
                        let target_x2 = coins[i].get_x();
                        coins[i].set_x(target_x2 - 3000.0);
                    }
                    coins_gone = 0;
                }
            }
        }
        for i in 0..enemies.len() {
            enemies[i].draw();
        }
        lbl_settings_info.draw();
        img.draw();
        next_frame().await;
    }
}
