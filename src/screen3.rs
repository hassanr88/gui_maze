use macroquad::prelude::*;
use crate::ui::label::Label;

pub async fn run(mut money: i32) -> (String, i32) {
    let mut lbl_title = Label::new("PACMAN", 230.0, 275.0, 200);
    let mut lbl_start = Label::new("PRESS SPACE TO BEGIN!", 250.0, 500.0, 50);
    lbl_title.with_colors(WHITE, Some(BLACK));
    lbl_start.with_colors(WHITE, Some(BLACK));
    loop {
        clear_background(BLACK);
        if is_key_pressed(KeyCode::Space) {
            return ("screen1".to_string(), money);
        }
        lbl_title.draw();
        lbl_start.draw();
        next_frame().await;
    }
}
