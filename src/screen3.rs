use crate::ui::label::Label;
use crate::ui::still_image::StillImage;
use macroquad::prelude::*;

pub async fn run(best_time: usize) -> String {
    let title_font = load_ttf_font("assets/pacfont.ttf").await.unwrap();
    let text_font = load_ttf_font("assets/emulogic.ttf").await.unwrap();
    let mut lbl_best = Label::new(format!("BEST TIME {} S", best_time), 330.0, 138.0, 17);
    let mut lbl_title = Label::new("PACMAN", 150.0, 300.0, 112);
    let mut lbl_start = Label::new("PRESS SPACE TO BEGIN", 240.0, 606.0, 22);
    let mut lbl_controls = Label::new("WASD TO MOVE   SHIFT TO SPRINT   E TO SHOP", 150.0, 728.0, 15);
    lbl_best.with_colors(GOLD, None);
    lbl_title.with_colors(YELLOW, None);
    lbl_start.with_colors(BLACK, None);
    lbl_controls.with_colors(SKYBLUE, None);

    lbl_best.with_font(text_font.clone());
    lbl_title.with_font(title_font.clone());
    lbl_start.with_font(text_font.clone());
    lbl_controls.with_font(text_font.clone());
    let red_ghost = StillImage::new("assets/red_ghost.png", 76.0, 76.0, 128.0, 397.0, true, 1.0).await;
    let pink_ghost = StillImage::new("assets/pink_ghost.png", 76.0, 76.0, 210.0, 397.0, true, 1.0).await;
    let blue_ghost = StillImage::new("assets/blue_ghost.png", 76.0, 76.0, 292.0, 397.0, true, 1.0).await;
    let orange_ghost = StillImage::new("assets/orange_ghost.png", 76.0, 76.0, 374.0, 397.0, true, 1.0).await;
    let player = StillImage::new("assets/pac-man.png", 80.0, 80.0, 492.0, 395.0, true, 1.0).await;

    loop {
        clear_background(BLACK);
        if is_key_pressed(KeyCode::Space) {
            return "screen1".to_string();
        }

        draw_rectangle_lines(38.0, 48.0, 824.0, 804.0, 5.0, BLUE);
        draw_rectangle_lines(50.0, 60.0, 800.0, 780.0, 2.0, BLUE);
        lbl_best.draw();
        lbl_title.draw();
        red_ghost.draw();
        pink_ghost.draw();
        blue_ghost.draw();
        orange_ghost.draw();
        player.draw();
        for i in 0..5 {
            draw_circle(610.0 + i as f32 * 38.0, 435.0, 6.0, GOLD);
        }

        draw_rectangle(170.0, 568.0, 560.0, 76.0, ORANGE);
        draw_rectangle(170.0, 562.0, 560.0, 76.0, YELLOW);
        lbl_start.draw();
        lbl_controls.draw();
        next_frame().await;
    }
}
