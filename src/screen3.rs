use macroquad::prelude::*;

pub async fn run() -> String {

    loop {
        clear_background(WHITE);
        //draw_grid(50.0, BROWN);
        if is_key_pressed(KeyCode::Escape) {
            return "screen1".to_string();
        }
        next_frame().await;
    }
}
