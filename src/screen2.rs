use macroquad::prelude::*;
use crate::ui::label::Label;
use crate::ui::still_image::StillImage;
use crate::ui::text_button::TextButton;
use crate::utils::preload_image::TextureManager;

pub async fn run(mut money: i32) -> (String, i32) {
    let tm = TextureManager::new();
    tm.preload_all(&["assets/pac-man.png", "assets/coin.png", "assets/shelf.png", "assets/extra_life.png"])
        .await;
    let background = StillImage::from_preload(tm.get_preload("assets/shelf.png").unwrap(), 1000.0, 1100.0, 0.0, 0.0, true, 1.0);
    let smaller_size = StillImage::from_preload(tm.get_preload("assets/pac-man.png").unwrap(), 50.0, 50.0, 225.0, 550.0, true, 1.0);
    let money_coin = StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 50.0, 50.0, 680.0, 25.0, true, 1.0);
    let double_points = StillImage::from_preload(tm.get_preload("assets/coin.png").unwrap(), 50.0, 50.0, 450.0, 550.0, true, 1.0);
    let extra_life = StillImage::from_preload(tm.get_preload("assets/extra_life.png").unwrap(), 50.0, 50.0, 675.0, 550.0, true, 1.0);
    let lbl_out = Label::new("Press ESC to return to the maze.", 50.0, 50.0, 30);
    let mut lbl_money = Label::new("", 750.0, 55.0, 30);
    let lbl_small_size = Label::new("Smaller Size", 175.0, 630.0, 30);
    let lbl_double_points = Label::new("Double Points", 400.0, 630.0, 30);
    let lbl_extra_life = Label::new("Extra Life", 635.0, 630.0, 30);
    let btn_buy_double_points = TextButton::new(375.0, 730.0, 200.0, 60.0, "Purchase Double Points", BLACK, GRAY, 18);
    let btn_buy_small_size = TextButton::new(135.0, 730.0, 200.0, 60.0, "Purchase Small Size", BLACK, GRAY, 20);
    let btn_buy_extra_life = TextButton::new(615.0, 730.0, 200.0, 60.0, "Purchase Extra Life", BLACK, GRAY, 20);
    loop {
        clear_background(WHITE);
        lbl_money.set_text(&format!("{}", money));
        if is_key_pressed(KeyCode::Escape) {
            return ("screen1".to_string(), money);
        }
        if btn_buy_small_size.click() {

        }
        if btn_buy_double_points.click() {

        }
        if btn_buy_extra_life.click() {

        }

        background.draw();
        lbl_out.draw();
        smaller_size.draw();
        lbl_money.draw();
        money_coin.draw();
        lbl_small_size.draw();
        double_points.draw();
        lbl_double_points.draw();
        extra_life.draw();
        lbl_extra_life.draw();
        next_frame().await;
    }
}
