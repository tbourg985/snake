use macroquad::miniquad::native::linux_x11::libx11::Screen;
use macroquad::{prelude::*, window as macroq_window};
use crate::window::Display;

pub mod window;
pub mod layout;

const FULLSCREEN: bool = false;
const WINDOWLABEL : &str = "Snake";
const NUM_COLUMNS: u32 = 16;
const NUM_ROWS: u32 = 16;
const SNAKE_HEAD_URI: &str = "";

// rgba(162, 209, 73)
// rgba(170, 215, 81)
// rgba(170, 215, 81)
// rgba(170, 215, 81)
#[macroquad::main("BasicShapes","Texture")]
async fn main() {

    let screen_config = window::ScreenConfig::new();
    //let image = load_texture("").await.unwrap();
    // let screen_width = image.width();
    // let screen_height = image.height();
    // let dpi = screen_dpi_scale();
    // screen_config::

    let display = Display::new(&screen_config);

    loop {


        display.display_grid();

        // draw_circle(screen_width() - 30.0, screen_height() - 30.0, 15.0, YELLOW);
        // draw_text("HELLO", 40.0, 50.0, 20.0, DARKGRAY);
        // draw_line(40.0, 40.0, 100.0, 200.0, 15.0, BLUE);

        //draw_texture(&image,0.0,0.0,WHITE);

        //draw_grid(10, 100., BLACK, GRAY);
        next_frame().await
    }

}

