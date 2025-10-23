use macroquad::miniquad::native::linux_x11::libx11::Screen;
use macroquad::{prelude::*, window as macroq_window};
use crate::window::Display;

pub mod window;
pub mod layout;

const FULLSCREEN: bool = true;
const WINDOWLABEL : &str = "Snake";
const NUM_COLUMNS: u32 = 16;
const NUM_ROWS: u32 = 16;

// rgba(162, 209, 73)
// rgba(170, 215, 81)
// rgba(170, 215, 81)
// rgba(170, 215, 81)
#[macroquad::main("BasicShapes","Texture")]
async fn main() {

    let screen_config = window::ScreenConfig::new();

    // let screen_width = image.width();
    // let screen_height = image.height();
    // let dpi = screen_dpi_scale();
    // screen_config::

    let display;
    match Display::new(&screen_config) {
        Ok(res) => { display = res },
        Err(e) => { eprintln!("Error initializing display : \"{}\"", e);
            std::process::exit(1);}
    }


    //let image = load_texture("").await.unwrap();
    loop {


        display.display_grid();
        display.display_snake_head();

        // draw_circle(screen_width() - 30.0, screen_height() - 30.0, 15.0, YELLOW);
        // draw_text("HELLO", 40.0, 50.0, 20.0, DARKGRAY);
        // draw_line(40.0, 40.0, 100.0, 200.0, 15.0, BLUE);

        //draw_texture(&image,0.0,0.0,WHITE);

        //draw_grid(10, 100., BLACK, GRAY);
        next_frame().await
    }

}

