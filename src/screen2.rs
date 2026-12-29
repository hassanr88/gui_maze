use macroquad::prelude::*;
use crate::screen3::centered_label;
use crate::ui::label::Label;
use crate::ui::still_image::StillImage;
use crate::ui::text_button::TextButton;

pub async fn run(money: &mut i32, small_size: &mut bool, double_points: &mut bool, lives: &mut i32) {
    let text_font = load_ttf_font("assets/emulogic.ttf").await.unwrap();
    let lbl_title = centered_label("POWER SHOP", 142.0, 40, YELLOW, &text_font);
    let mut lbl_message = centered_label("UPGRADES LAST THIS ROUND", 730.0, 14, GOLD, &text_font);
    let lbl_out = centered_label("PRESS ESC TO RETURN TO THE MAZE", 788.0, 15, SKYBLUE, &text_font);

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
    lbl_small_size.with_font(text_font.clone());
    lbl_double_points.with_font(text_font.clone());
    lbl_extra_life.with_font(text_font.clone());
    btn_buy_small_size.with_font(text_font.clone());
    btn_buy_double_points.with_font(text_font.clone());
    btn_buy_extra_life.with_font(text_font.clone());

    loop {
        clear_background(BLACK);
        if is_key_pressed(KeyCode::Escape) {
            return;
        }

        draw_rectangle_lines(38.0, 48.0, 824.0, 804.0, 5.0, BLUE);
        draw_rectangle_lines(50.0, 60.0, 800.0, 780.0, 2.0, BLUE);
        lbl_title.draw();
        let balance = format!("COINS {}   LIVES {}", money, lives);
        centered_label(&balance, 207.0, 20, GOLD, &text_font).draw();
        lbl_message.draw();
        for row_y in [260.0, 410.0, 560.0] {
            draw_rectangle(90.0, row_y, 720.0, 120.0, Color::from_hex(0x111932));
        }
        smaller_size.draw();
        double_coin.draw();
        extra_life.draw();
        lbl_small_size.draw();
        lbl_double_points.draw();
        lbl_extra_life.draw();
        lbl_out.draw();

        if *small_size {
            btn_buy_small_size.set_text("OWNED");
        }
        if *double_points {
            btn_buy_double_points.set_text("OWNED");
        }

        if btn_buy_small_size.click() && !*small_size {
            if *money >= 200 {
                *money -= 200;
                *small_size = true;
                lbl_message = centered_label("SMALLER SIZE ACTIVE", 730.0, 14, GOLD, &text_font);
            } else {
                lbl_message = centered_label("NOT ENOUGH COINS", 730.0, 14, GOLD, &text_font);
            }
        }
        if btn_buy_double_points.click() && !*double_points {
            if *money >= 300 {
                *money -= 300;
                *double_points = true;
                lbl_message = centered_label("EACH COIN IS NOW WORTH 200", 730.0, 14, GOLD, &text_font);
            } else {
                lbl_message = centered_label("NOT ENOUGH COINS", 730.0, 14, GOLD, &text_font);
            }
        }
        if btn_buy_extra_life.click() {
            if *money >= 400 {
                *money -= 400;
                *lives += 1;
                lbl_message = centered_label("EXTRA LIFE ADDED", 730.0, 14, GOLD, &text_font);
            } else {
                lbl_message = centered_label("NOT ENOUGH COINS", 730.0, 14, GOLD, &text_font);
            }
        }
        next_frame().await;
    }
}
