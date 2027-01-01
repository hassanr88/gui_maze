use crate::ui::label::Label;
use crate::ui::messagebox::MessageBox;
use crate::ui::still_image::StillImage;
use crate::utils::collision::check_collision;
use crate::utils::preload_image::TextureManager;
use macroquad::prelude::*;

fn chase(enemy: &mut StillImage, speed: f32, player: &StillImage) {
    // move horizontally towards le player
    if enemy.get_x() < player.get_x() {
        enemy.set_x(enemy.get_x() + speed * get_frame_time());
    } else if enemy.get_x() > player.get_x() {
        enemy.set_x(enemy.get_x() - speed * get_frame_time());
    }

    //move vertically towards the player
    if enemy.get_y() < player.get_y() {
        enemy.set_y(enemy.get_y() + speed * get_frame_time());
    } else if enemy.get_y() > player.get_y() {
        enemy.set_y(enemy.get_y() - speed * get_frame_time());
    }
}

fn random_move(ghost: &mut StillImage, speed: f32, target_x: &mut f32, target_y: &mut f32) {
    //moves ghost to the x spot
    if ghost.get_x() < *target_x {
        ghost.set_x(ghost.get_x() + speed * get_frame_time());
    } else if ghost.get_x() > *target_x {
        ghost.set_x(ghost.get_x() - speed * get_frame_time());
    }
    //moves ghost to the y spot
    if ghost.get_y() < *target_y {
        ghost.set_y(ghost.get_y() + speed * get_frame_time());
    } else if ghost.get_y() > *target_y {
        ghost.set_y(ghost.get_y() - speed * get_frame_time());
    }

    //picks a new spot for the ghost to go to
    if (ghost.get_x() - *target_x).abs() < 5.0 && (ghost.get_y() - *target_y).abs() < 5.0 {
        *target_x = rand::gen_range(0.0, 860.0);
        *target_y = rand::gen_range(0.0, 860.0);
    }

    //keeps the ghost inside the screen
    if ghost.get_x() < 0.0 {
        ghost.set_x(0.0);
    }
    if ghost.get_x() > 860.0 {
        ghost.set_x(860.0);
    }
    if ghost.get_y() < 0.0 {
        ghost.set_y(0.0);
    }
    if ghost.get_y() > 860.0 {
        ghost.set_y(860.0);
    }
}

pub async fn run(
    stats: &mut [usize; 5],
    positions: &mut [Vec2; 7],
    coin_collected: &mut [bool; 8],
    player_image: &mut String,
    flags: &mut [bool; 3],
    round_values: &mut [f32; 4],
) -> String {
    //loading the saved values to start the game from where left off
    let mut money = stats[0];
    let mut best_time = stats[1];
    let mut lives = stats[2];
    let mut seconds_survived = stats[3];
    let mut target_coin = stats[4];
    let player_position = positions[0];
    let red_ghost_position = positions[1];
    let orange_ghost_position = positions[2];
    let pink_ghost_position = positions[3];
    let blue_ghost_position = positions[4];
    let mut pink_target_x = positions[5].x;
    let mut pink_target_y = positions[5].y;
    let mut blue_target_x = positions[6].x;
    let mut blue_target_y = positions[6].y;
    let small_size = flags[0];
    let double_points = flags[1];
    let mut out_of_stamina = flags[2];
    let mut survival_timer = round_values[0];
    let mut ghost_speed = round_values[1];
    let mut stamina = round_values[2];
    let mut protection_timer = round_values[3];
    let mut coins_gone = 0;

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
    let mut img = StillImage::from_preload(
        tm.get_preload(player_image).unwrap(),
        30.0,
        30.0,
        player_position.x,
        player_position.y,
        true,
        1.0,
    );
    let img2 = StillImage::from_preload(tm.get_preload("assets/maze.png").unwrap(), 900.0, 900.0, 0.0, 0.0, true, 1.0);
    let mut coins: Vec<StillImage> = vec![
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 671.0, 163.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 478.0, 50.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 382.0, 332.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 28.0, 163.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 189.0, 585.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 382.0, 838.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 575.0, 500.0, true, 1.0),
        StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 40.0, 40.0, 832.0, 585.0, true, 1.0),
    ];
    //hide the coins that were picked up before entering the shop.
    for i in 0..coins.len() {
        if coin_collected[i] {
            coins_gone += 1;
            let coin_x = coins[i].get_x();
            coins[i].set_x(coin_x + 3000.0);
        }
    }
    let blue_detection_radius = 200.0;
    let mut red_ghost = StillImage::from_preload(
        tm.get_preload("assets/red_ghost.png").unwrap(),
        40.0,
        40.0,
        red_ghost_position.x,
        red_ghost_position.y,
        true,
        1.0,
    );
    let mut orange_ghost = StillImage::from_preload(
        tm.get_preload("assets/orange_ghost.png").unwrap(),
        40.0,
        40.0,
        orange_ghost_position.x,
        orange_ghost_position.y,
        true,
        1.0,
    );
    let mut pink_ghost = StillImage::from_preload(
        tm.get_preload("assets/pink_ghost.png").unwrap(),
        40.0,
        40.0,
        pink_ghost_position.x,
        pink_ghost_position.y,
        true,
        1.0,
    );
    let mut blue_ghost = StillImage::from_preload(
        tm.get_preload("assets/blue_ghost.png").unwrap(),
        40.0,
        40.0,
        blue_ghost_position.x,
        blue_ghost_position.y,
        true,
        1.0,
    );
    let text_font = load_ttf_font("assets/emulogic.ttf").await.unwrap();
    let mut lbl_stats = Label::new("", 10.0, 19.0, 12);
    lbl_stats.with_font(text_font.clone());
    lbl_stats.with_colors(WHITE, None);

    if small_size {
        img.set_zoom(0.7); // I wanted to try out the zoom stuff from the module
    }

    //Start timing after all the pictures have loaded or else the timer will start too early.
    next_frame().await;
    loop {
        clear_background(BLACK);

        //save where everyone is before main.rs opens the shop.
        if is_key_pressed(KeyCode::E) {
            positions[0] = img.pos();
            positions[1] = red_ghost.pos();
            positions[2] = orange_ghost.pos();
            positions[3] = pink_ghost.pos();
            positions[4] = blue_ghost.pos();
            positions[5] = vec2(pink_target_x, pink_target_y);
            positions[6] = vec2(blue_target_x, blue_target_y);
            *player_image = img.get_filename().to_string();
            *stats = [money, best_time, lives, seconds_survived, target_coin];
            flags[2] = out_of_stamina;
            *round_values = [survival_timer, ghost_speed, stamina, protection_timer];
            return "screen2".to_string();
        }

        survival_timer += get_frame_time();
        while survival_timer >= 1.0 {
            survival_timer -= 1.0;
            seconds_survived += 1;
            if seconds_survived > best_time {
                best_time = seconds_survived;
            }
            //every 15 seconds the ghosts get a little faster.
            if seconds_survived % 15 == 0 && ghost_speed < 180.0 {
                ghost_speed += 10.0;
            }
        }

        chase(&mut red_ghost, ghost_speed, &img);
        //getting the distance using the pythag theorm 
        let x_difference = blue_ghost.get_x() - img.get_x();
        let y_difference = blue_ghost.get_y() - img.get_y();
        let player_distance = (x_difference * x_difference + y_difference * y_difference).sqrt();
        //checking the radius to then chase or else js move randomly. 
        if player_distance <= blue_detection_radius {
            chase(&mut blue_ghost, ghost_speed, &img);
        } else {
            random_move(&mut blue_ghost, ghost_speed, &mut blue_target_x, &mut blue_target_y);
        }
        random_move(&mut pink_ghost, ghost_speed, &mut pink_target_x, &mut pink_target_y);
        //Skip coins the player picked up or the ghost already reached.
        if coins[target_coin].get_x() > 900.0 || check_collision(&orange_ghost, &coins[target_coin], 2) {
            target_coin += 1;
            if target_coin == coins.len() {
                target_coin = 0;
            }
        } else {
            chase(&mut orange_ghost, ghost_speed, &coins[target_coin]);
        }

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

        // Normalize the movement to prevent faster diagonal movement
        if move_dir.length() > 0.0 {
            move_dir = move_dir.normalize();
        }

        //hold shift while moving to sprint. release it to recharge.
        let mut player_speed = 200.0;
        let shift_pressed = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        if !shift_pressed {
            out_of_stamina = false;
        }
        if shift_pressed && move_dir.length() > 0.0 && !out_of_stamina {
            player_speed = 320.0;
            stamina -= get_frame_time();
            if stamina <= 0.0 {
                stamina = 0.0;
                out_of_stamina = true;
            }
        } else {
            stamina += get_frame_time();
            if stamina > 5.0 {
                stamina = 5.0;
            }
        }
        let movement = move_dir * player_speed * get_frame_time().min(0.05);

        //save old pos in case of collision
        let old_pos = img.pos();

        // Move X first
        if movement.x != 0.0 {
            img.set_x(img.get_x() + movement.x);
            if check_collision(&img, &img2, 1) {
                img.set_x(old_pos.x); // Undo if collision happens
            }

            let right_edge = 900.0 - img.size().x;
            if movement.x > 0.0 && img.get_x() >= right_edge {
                img.set_x(0.0);
            } else if movement.x < 0.0 && img.get_x() <= 0.0 {
                img.set_x(right_edge);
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
        //when the player interacts with the coins, it removes them from the map by sending them 3000 pixels away. (Im lazy)
        for i in 0..coins.len() {
            coins[i].draw();
            if check_collision(&img, &coins[i], 2) {
                let target_x = coins[i].get_x();
                coins[i].set_x(target_x + 3000.0);
                if double_points {
                    money += 200;
                } else {
                    money += 100;
                }
                coin_collected[i] = true;
                coins_gone += 1;
                if coins_gone >= 8 {
                    for i in 0..8 {
                        let target_x2 = coins[i].get_x();
                        coins[i].set_x(target_x2 - 3000.0);
                    }
                    *coin_collected = [false; 8];
                    coins_gone = 0;
                }
            }
        }
        red_ghost.draw();
        orange_ghost.draw();
        pink_ghost.draw();
        blue_ghost.draw();
        img.draw();

        lbl_stats.set_text(format!(
            "TIME {}S   BEST {}S   COINS {}   LIVES {}   E SHOP",
            seconds_survived, best_time, money, lives
        ));
        lbl_stats.draw();
        //it took so long to get this right
        draw_rectangle(700.0, 8.0, 180.0, 11.0, DARKGRAY);
        draw_rectangle(700.0, 8.0, stamina * 36.0, 11.0, SKYBLUE);

        //give the player time to escape after losing a life with a protection barrier. Otherwise, take away a life.
        if protection_timer > 0.0 {
            protection_timer -= get_frame_time();
            let player_center = img.pos() + img.size() / 2.0;
            draw_circle_lines(player_center.x, player_center.y, 23.0, 2.0, SKYBLUE);
        } else if check_collision(&img, &red_ghost, 2)
            || check_collision(&img, &orange_ghost, 2)
            || check_collision(&img, &pink_ghost, 2)
            || check_collision(&img, &blue_ghost, 2)
        {
            lives -= 1;
            if lives > 0 {
                protection_timer = 2.0;
            } else {
                let result = format!("SURVIVED {}S   BEST {}S", seconds_survived, best_time);
                let mut game_over_box = MessageBox::info("GAME OVER!", result);
                game_over_box.with_font_sizes(16.0, 12.0, 12.0);
                game_over_box.with_font(text_font.clone());
                game_over_box.show();
                while game_over_box.is_visible() {
                    clear_background(BLACK);
                    game_over_box.draw();
                    next_frame().await;
                }
                next_frame().await;
                stats[0] = money;
                stats[1] = best_time;
                return "screen3".to_string();
            }
        }
        next_frame().await;
    }
}
