use image::ImageError;
use macroquad::{prelude::*, window as macroq_window, color};
use screen_size::get_primary_screen_size;
use crate::{FULLSCREEN, NUM_COLUMNS, NUM_ROWS};
enum ScreenMode {
    FULLSCREEN,
    WINDOWED { width: f32, height: f32 },
}

pub struct ScreenConfig {
    /*
     **  size : (width,height)
     */
    scr_size: (f32, f32),
    screen_mode: ScreenMode,
}

impl ScreenConfig {
    pub fn new() -> Self {
        let (width, height) = get_primary_screen_size().unwrap();
        ScreenConfig {
            scr_size: (
                width as f32,
                height as f32,
            ),
            screen_mode: Self::get_screen_mode(),
        }
    }

    /*
    ** If is fullscreen returns the fullscreen variant, if not returns the window variant with the correct dimensions
    ** (both width and height get the size of smallest screen dimension).
    */
    fn get_screen_mode() -> ScreenMode {
        if FULLSCREEN {
            set_fullscreen(FULLSCREEN);
            return ScreenMode::FULLSCREEN;
        }
        let get_smallest_size = snake::get_smallest_dimension(&(get_primary_screen_size().unwrap().0 as f32), &(get_primary_screen_size().unwrap().1 as f32));
        request_new_screen_size(get_smallest_size, get_smallest_size);
        ScreenMode::WINDOWED {
            width: get_smallest_size,
            height: get_smallest_size,
        }
    }

}

pub struct Display {
    snake_head_png: Image,
    tile_size: f32,
    grid_size: f32,
    grid_pos: (u32, u32),
    grid_layout: [(f32, f32, Color);(NUM_ROWS*NUM_COLUMNS) as usize]
}

impl Display {

    const TILE_LIGHT: Color = Color::new(0.64, 0.82, 0.29, 1.);
    const TILE_DARK: Color = Color::new(0.67, 0.84, 0.32, 1.);
    const BACKGROUNDCOLOR: Color = Color::new(0.34, 0.54, 0.2, 1.);

    pub fn new(screen_config: &ScreenConfig) -> Result<Display, macroquad::Error> {
        match Image::from_file_with_format(include_bytes!("assets/snake_head.png"),Some(ImageFormat::Png)) {
            Ok(snake_head_png) => Ok(Display {
                snake_head_png,
                tile_size: Display::calc_tile_size(screen_config),
                grid_size: Display::calc_grid_size(screen_config),
                grid_pos: (0, 0),
                grid_layout: Self::build_grid_layout(Display::calc_tile_size(screen_config)),
            }),
            Err(err) => Err(err),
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
        clear_background(Self::BACKGROUNDCOLOR);
        let _ : Vec<()> = self.grid_layout.clone().into_iter().map(|(x, y, color)| {
            draw_rectangle(x, y, self.tile_size.clone(), self.tile_size.clone(), color);
        }).collect();
        let t= 1;
        //draw_rectangle(x, y, self.tile_size, self.tile_size, color);
    }

    fn calc_grid_size(screen_config: &ScreenConfig) -> f32 {
        match screen_config.screen_mode {
            ScreenMode::WINDOWED { width, height } => height * 0.8,
            ScreenMode::FULLSCREEN => screen_config.scr_size.1 * 0.8,
        }
    }

    fn calc_tile_size(screen_config: &ScreenConfig) -> f32 {
        match screen_config.screen_mode {
            ScreenMode::WINDOWED { width, height } => (height / NUM_ROWS as f32) * 0.8,
            ScreenMode::FULLSCREEN => (screen_config.scr_size.1 / NUM_ROWS as f32) * 0.8,
        }
    }

    pub fn get_snake_head(&self) -> &Image {
        &self.snake_head_png
    }

    /**
    ** To resize snake head correctly
    **/
    fn get_snake_head_dimensions(&self) -> (f32, f32) {
        let width = self.get_snake_head().width as f32; let height = self.get_snake_head().height as f32;

        if width > height {
            let scale = height / width;
            (self.tile_size - 2., (self.tile_size - 2.) * scale) // (height, width)
        }
        else {
            let scale = width / height;
            ((self.tile_size - 2.) * scale, self.tile_size - 2.) // (height, width)
        }
    }

    pub fn display_snake_head(&self) {
        let new_head_dimensions= self.get_snake_head_dimensions();
        draw_texture_ex(
            &Texture2D::from_image(self.get_snake_head()),
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size : Some(Vec2::new(new_head_dimensions.0,new_head_dimensions.1)),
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
