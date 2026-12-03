use macroquad::prelude::*;

use crate::ui::label::Label;
use crate::ui::still_image::StillImage;
use crate::utils::preload_image::TextureManager;

pub async fn run() -> String {
    let tm = TextureManager::new();
    tm.preload_all(&[
        "assets/pac-man.png",
        "assets/maze.png",
        "assets/pac-man-left.png",
        "assets/pac-man-down.png",
        "assets/pac-man-up.png",
        "assets/coin.png",
    ])
    .await;
    let mut img = StillImage::from_preload(tm.get_preload("assets/pac-man.png").unwrap(), 40.0, 40.0, -10.0, 458.0, true, 1.0);
    let mut lbl_out = Label::new("", 50.0, 100.0, 30);
    let mut lbl_settings_info = Label::new("Press E to close the shop", 50.0, 100.0, 30);
    lbl_settings_info.with_colors(foreground, background)
    let mut money = 0;

    // Speed of movement in pixels per second
    const MOVE_SPEED: f32 = 200.0;

    loop {
        clear_background(BLACK);
        //draw_grid(50.0, BROWN);
        if is_key_pressed(KeyCode::Escape) {
            return "screen1".to_string();
        }
        lbl_settings_info.draw();
        next_frame().await;
    }
}
