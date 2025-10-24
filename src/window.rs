use image::ImageError;
use macroquad::{prelude::*, window as macroq_window, color};
use screen_size::get_primary_screen_size;
use crate::{FULL_SCREEN, NUM_COLUMNS, NUM_ROWS};
use crate::{core, utils};
use crate::core::Entity;
use std::cell::{RefCell, RefMut};

pub enum ScreenMode {
    FULLSCREEN,
    WINDOWED { width: f32, height: f32 },
}

pub struct ScreenSize {
    width: f32,
    pub(crate) height: f32,
}

pub struct ScreenConfig {
    /*
     **  size : (width,height)
     */
    pub scr_size: ScreenSize,
    pub screen_mode: ScreenMode,
}

impl ScreenConfig {
    pub fn new() -> Self {
        let (width, height) = get_primary_screen_size().unwrap();
        ScreenConfig { scr_size: ( ScreenSize {
                width : width as f32,
                height : height as f32,
            }),
            screen_mode: Self::get_screen_mode(),
        }
    }

    /*
    ** If is fullscreen returns the fullscreen variant, if not returns the window variant with the correct dimensions
    ** (both width and height get the size of smallest screen dimension).
    */
    fn get_screen_mode() -> ScreenMode {
        if FULL_SCREEN {
            set_fullscreen(FULL_SCREEN);
            return ScreenMode::FULLSCREEN;
        }
        let get_smallest_size = crate::utils::get_smallest_dimension(&(get_primary_screen_size().unwrap().0 as f32), &(get_primary_screen_size().unwrap().1 as f32));
        request_new_screen_size(get_smallest_size, get_smallest_size);
        ScreenMode::WINDOWED {
            width: get_smallest_size,
            height: get_smallest_size,
        }
    }

}

pub struct Display{
    tile_size: f32,
    grid_size: f32,
    grid_pos: (u32, u32),
    grid_layout: [(f32, f32, Color);(NUM_ROWS*NUM_COLUMNS) as usize],
}

impl Display {

    const TILE_LIGHT: Color = Color::new(0.64, 0.82, 0.29, 1.);
    const TILE_DARK: Color = Color::new(0.67, 0.84, 0.32, 1.);
    const BACKGROUND_COLOR: Color = Color::new(0.34, 0.54, 0.2, 1.);
    const APPLE_RED : Color = Color::new(0.91, 0.28, 0.11, 1.);
    const SNAKE_BLUE : Color = Color::new(0.27, 0.45, 0.91, 1.);


    pub fn new(screen_config: &ScreenConfig) -> Self {
        Display {
                tile_size: super::utils::default_tile_size(screen_config, NUM_ROWS),
                grid_size: utils::default_grid_size(screen_config),
                grid_pos: (0, 0),
                grid_layout: Self::build_grid_layout(utils::default_tile_size(screen_config, NUM_ROWS)),
            }

    }
    
    fn build_grid_layout(tile_size : f32) -> [(f32, f32, Color);(NUM_ROWS*NUM_COLUMNS) as usize] {
        let mut grid  = [(0.,0.,WHITE);(NUM_ROWS*NUM_COLUMNS) as usize];
        let mut x : f32 = 0.;
        let mut y : f32 = 0.;
        let mut color;
        let mut tile_num : usize = 0;

        for i  in 0..NUM_ROWS  {
            for j in 0..NUM_COLUMNS {
                // rgba(170, 215, 81)
                color = if  (i % 2 == 0 && j % 2 == 0) || (i%2== 1 && j%2==1) { Self::TILE_LIGHT } else { Self::TILE_DARK };
                //draw_rectangle(x, y, self.tile_size, self.tile_size, color);
                grid[tile_num] = (x, y, color);
                tile_num += 1;
                x += tile_size;
            }
            x = 0.;
            y += tile_size;
        }
        return grid;
    }

    pub fn display_grid(&self) -> () {
        clear_background(Self::BACKGROUND_COLOR);
        let _ : Vec<()> = self.grid_layout.clone().into_iter().map(|(x, y, color)| {
            draw_rectangle(x, y, self.tile_size.clone(), self.tile_size.clone(), color);
        }).collect();
        let t= 1;
        //draw_rectangle(x, y, self.tile_size, self.tile_size, color);
    }

    pub fn display_entity(&self, entity : &impl Entity) -> () {
        //println!("{:?}",Vec2::new(entity.get_entity_default_dimensions().width,entity.get_entity_default_dimensions().height));
            draw_texture_ex(
                &Texture2D::from_image(entity.get_entity_png()),
                *entity.get_entity_coords_x(),
                *entity.get_entity_coords_y(),
                WHITE,
                DrawTextureParams {
                    dest_size : Some(Vec2::new(entity.get_entity_default_dimensions().width,entity.get_entity_default_dimensions().height)),
                    //dest_size : Some(Vec2::new(100.,100.)),
                    .. Default::default()
                },
            );

    }


}

//
// #[cfg(test)]
// mod tests {
//     use super::*;
//
//     #[test]
//     fn window_ops() {
//         assert_eq!(ScreenConfig::get_smallest_dimension(&2., &2.), 2.);
//         assert_eq!(ScreenConfig::get_smallest_dimension(&3., &2.), 2.);
//         assert_eq!(ScreenConfig::get_smallest_dimension(&2., &3.), 2.);
//         //assert_eq!(Display::calc_tile_size(&16., &600.), 30.);
//     }
// }
