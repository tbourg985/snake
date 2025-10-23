use macroquad::{prelude::*, window as macroq_window, color};
use screen_size::get_primary_screen_size;
use crate::{window, FULLSCREEN, NUM_COLUMNS, NUM_ROWS, SNAKE_HEAD_URI};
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
        let get_smallest_size = Self::get_smallest_dimension(&(get_primary_screen_size().unwrap().0 as f32), &(get_primary_screen_size().unwrap().1 as f32));
        request_new_screen_size(get_smallest_size, get_smallest_size);
        ScreenMode::WINDOWED {
            width: get_smallest_size,
            height: get_smallest_size,
        }
    }

    fn get_smallest_dimension(width: &f32, height: &f32) -> f32 {
        if width > height {
            return height.clone();
        }
        width.clone()
    }
}

pub struct Display {
    snake_head_png: &'static str,
    tile_size: f32,
    grid_size: f32,
    grid_pos: (u32, u32),
}

impl Display {

    const TILE_LIGHT: Color = Color::new(0.64, 0.82, 0.29, 1.);
    const TILE_DARK: Color = Color::new(0.67, 0.84, 0.32, 1.);
    const BACKGROUNDCOLOR: Color = Color::new(0.34, 0.54, 0.2, 1.);

    pub fn new(screen_config: &ScreenConfig) -> Self {
        Display {
            snake_head_png: SNAKE_HEAD_URI,
            tile_size: Display::calc_tile_size(screen_config),
            grid_size: Display::calc_grid_size(screen_config),
            grid_pos: (0, 0),
        }
    }

    pub fn display_grid(&self) {
        clear_background(Self::BACKGROUNDCOLOR);
        let mut x : f32 = 0.;
        let mut y : f32 = 0.;
        let mut color;
        self.tile_size;
        for i  in 0..NUM_ROWS  {
            for j in 0..NUM_COLUMNS {
                // rgba(170, 215, 81)
                color = if  (i % 2 == 0 && j % 2 == 0) || (i%2== 1 && j%2==1) { Self::TILE_LIGHT } else { Self::TILE_DARK };
                draw_rectangle(x, y, self.tile_size, self.tile_size, color);
                x += self.tile_size;
            }
            x = 0.;
            y += self.tile_size;
        }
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

}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_ops() {
        assert_eq!(ScreenConfig::get_smallest_dimension(&2., &2.), 2.);
        assert_eq!(ScreenConfig::get_smallest_dimension(&3., &2.), 2.);
        assert_eq!(ScreenConfig::get_smallest_dimension(&2., &3.), 2.);
        //assert_eq!(Display::calc_tile_size(&16., &600.), 30.);
    }
}
