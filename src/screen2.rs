use crate::ui::label::Label;
use crate::ui::still_image::StillImage;
use crate::ui::text_button::TextButton;
use macroquad::prelude::*;

pub async fn run(stats: &mut [usize; 5], flags: &mut [bool; 3]) -> String {
    let mut money = stats[0];
    let mut lives = stats[2];
    let mut small_size = flags[0];
    let mut double_points = flags[1];

    let text_font = load_ttf_font("assets/emulogic.ttf").await.unwrap();
    let mut lbl_title = Label::new("POWER SHOP", 250.0, 142.0, 40);
    let mut lbl_message = Label::new("UPGRADES LAST THIS ROUND", 282.0, 730.0, 14);
    let mut lbl_out = Label::new("PRESS ESC TO RETURN TO THE MAZE", 217.0, 788.0, 15);
    let mut lbl_balance = Label::new("", 270.0, 207.0, 20);

    lbl_title.with_colors(YELLOW, None);
    lbl_message.with_colors(GOLD, None);
    lbl_out.with_colors(SKYBLUE, None);
    lbl_balance.with_colors(GOLD, None);

    lbl_title.with_font(text_font.clone());
    lbl_message.with_font(text_font.clone());
    lbl_out.with_font(text_font.clone());
    lbl_balance.with_font(text_font.clone());

    let smaller_size = StillImage::new("assets/pac-man.png", 48.0, 48.0, 146.0, 296.0, true, 1.0).await;
    let double_coin = StillImage::new("assets/coin.png", 62.0, 62.0, 139.0, 439.0, true, 1.0).await;
    let extra_life = StillImage::new("assets/extra_life.png", 72.0, 72.0, 134.0, 584.0, true, 1.0).await;

    let mut lbl_small_size = Label::new("SMALLER SIZE", 240.0, 327.0, 20);
    let mut lbl_double_points = Label::new("DOUBLE POINTS", 240.0, 477.0, 20);
    let mut lbl_extra_life = Label::new("EXTRA LIFE", 240.0, 627.0, 20);
    let mut btn_buy_small_size = TextButton::new(610.0, 291.0, 150.0, 58.0, "BUY 200", BLUE, DARKBLUE, 15);
    let mut btn_buy_double_points = TextButton::new(610.0, 441.0, 150.0, 58.0, "BUY 300", BLUE, DARKBLUE, 15);
    let mut btn_buy_extra_life = TextButton::new(610.0, 591.0, 150.0, 58.0, "BUY 400", BLUE, DARKBLUE, 15);

    lbl_small_size.with_colors(WHITE, None);
    lbl_double_points.with_colors(WHITE, None);
    lbl_extra_life.with_colors(WHITE, None);
    //the .clone is just borrowing the text font.
    lbl_small_size.with_font(text_font.clone());
    lbl_double_points.with_font(text_font.clone());
    lbl_extra_life.with_font(text_font.clone());
    btn_buy_small_size.with_font(text_font.clone());
    btn_buy_double_points.with_font(text_font.clone());
    btn_buy_extra_life.with_font(text_font.clone());

    loop {
        clear_background(BLACK);
        if is_key_pressed(KeyCode::Escape) {
            stats[0] = money;
            stats[2] = lives;
            flags[0] = small_size;
            flags[1] = double_points;
            return "screen1".to_string();
        }

        draw_rectangle_lines(38.0, 48.0, 824.0, 804.0, 5.0, BLUE);
        draw_rectangle_lines(50.0, 60.0, 800.0, 780.0, 2.0, BLUE);
        lbl_title.draw();
        lbl_balance.set_text(format!("COINS {}   LIVES {}", money, lives));
        lbl_balance.draw();
        lbl_message.draw();
        draw_rectangle(90.0, 260.0, 720.0, 120.0, DARKBLUE);
        draw_rectangle(90.0, 410.0, 720.0, 120.0, DARKBLUE);
        draw_rectangle(90.0, 560.0, 720.0, 120.0, DARKBLUE);
        smaller_size.draw();
        double_coin.draw();
        extra_life.draw();
        lbl_small_size.draw();
        lbl_double_points.draw();
        lbl_extra_life.draw();
        lbl_out.draw();

        if small_size {
            btn_buy_small_size.set_text("OWNED");
        }
        if double_points {
            btn_buy_double_points.set_text("OWNED");
        }

        if btn_buy_small_size.click() && !small_size {
            if money >= 200 {
                money -= 200;
                small_size = true;
                lbl_message.set_text("SMALLER SIZE ACTIVE");
                lbl_message.set_position(317.0, 730.0);
            } else {
                lbl_message.set_text("NOT ENOUGH COINS");
                lbl_message.set_position(338.0, 730.0);
            }
        }
        if btn_buy_double_points.click() && !double_points {
            if money >= 300 {
                money -= 300;
                double_points = true;
                lbl_message.set_text("EACH COIN IS NOW WORTH 200");
                lbl_message.set_position(275.0, 730.0);
            } else {
                lbl_message.set_text("NOT ENOUGH COINS");
                lbl_message.set_position(338.0, 730.0);
            }
        }
        if btn_buy_extra_life.click() {
            if money >= 400 {
                money -= 400;
                lives += 1;
                lbl_message.set_text("EXTRA LIFE ADDED");
                lbl_message.set_position(338.0, 730.0);
            } else {
                lbl_message.set_text("NOT ENOUGH COINS");
                lbl_message.set_position(338.0, 730.0);
            }
        }
        next_frame().await;
    }
}
