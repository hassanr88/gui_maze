use macroquad::prelude::*;
use crate::ui::label::Label;
use crate::ui::still_image::StillImage;

// Centre the text on the 900 pixel screen.
pub fn centered_label(text: &str, y: f32, size: u16, color: Color, font: &Font) -> Label {
    let text_width = measure_text(text, Some(font), size, 1.0).width;
    let mut label = Label::new(text, 450.0 - text_width / 2.0, y, size);
    label.with_colors(color, None);
    label.with_font(font.clone());
    label
}

pub async fn run(best_time: i32) {
    let title_font = load_ttf_font("assets/pacfont.ttf").await.unwrap();
    let text_font = load_ttf_font("assets/emulogic.ttf").await.unwrap();

    let lbl_best = centered_label(&format!("BEST TIME  {} S", best_time), 138.0, 17, GOLD, &text_font);
    let lbl_title = centered_label("PACMAN", 300.0, 112, YELLOW, &title_font);
    let lbl_start = centered_label("PRESS SPACE TO BEGIN", 606.0, 22, BLACK, &text_font);
    let lbl_controls = centered_label("WASD TO MOVE   SHIFT TO SPRINT   E TO SHOP", 728.0, 15, SKYBLUE, &text_font);

    let red_ghost = StillImage::new("assets/red_ghost.png", 76.0, 76.0, 128.0, 397.0, true, 1.0).await;
    let pink_ghost = StillImage::new("assets/pink_ghost.png", 76.0, 76.0, 210.0, 397.0, true, 1.0).await;
    let blue_ghost = StillImage::new("assets/blue_ghost.png", 76.0, 76.0, 292.0, 397.0, true, 1.0).await;
    let orange_ghost = StillImage::new("assets/orange_ghost.png", 76.0, 76.0, 374.0, 397.0, true, 1.0).await;
    let player = StillImage::new("assets/pac-man.png", 80.0, 80.0, 492.0, 395.0, true, 1.0).await;

    loop {
        clear_background(BLACK);
        if is_key_pressed(KeyCode::Space) {
            return;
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
