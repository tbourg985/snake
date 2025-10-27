use macroquad::{prelude::*, window as macroq_window};
use std::cell::RefCell;

pub mod window;
pub mod core;
pub mod utils;

use macroquad::miniquad::native::linux_x11::libx11::Screen;

pub const FULL_SCREEN: bool = false;
const WINDOW_LABEL: &str = "Snake";
const NUM_COLUMNS: u32 = 16;
const NUM_ROWS: u32 = 16;
const DEFAULT_SPEED: f32 = 3.;

const FPS: u64 = 60;

#[macroquad::main("BasicShapes","Texture")]
async fn main() {
    use crate::core::{Entity,Movable,Item};

    let screen_config = window::ScreenConfig::new();

    // let screen_width = image.width();
    // let screen_height = image.height();
    // let dpi = screen_dpi_scale();
    // screen_config::

    let mut display= window::Display::new(&screen_config);

    let grid = core::Grid::new(&screen_config);
    let mut snakehead = &mut core::Snakehead::spawn(100.,100.,&grid);

    let mut controls = core::Controls::new();
    //let image = load_texture("").await.unwrap();
    snakehead.initialize_params(&grid);
    let i = 0;
    loop {
        controls.buffer_keys();

        let new_move;

        if  snakehead.moving(&grid) == false {
            if let Some(get_move) = snakehead.get_move(&mut controls) {
                new_move = get_move;
            }
            else {
                new_move = snakehead.get_direction().clone();
            }
            snakehead.move_to(new_move, &grid);
        }
        //snakehead.move_to(&grid);
        display.display_grid();
        display.display_entity(snakehead);


        next_frame().await;
        //std::thread::sleep(std::time::Duration::from_millis(1000 / FPS));
    }
}

