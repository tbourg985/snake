use crate::window;

pub fn get_smallest_dimension(width: &f32, height: &f32) -> f32 {
    if width > height {
        return height.clone();
    }
    width.clone()
}

pub fn width_smallest_dimension(width: &f32, height: &f32) -> bool {
    if width > height {
        return false;
    }
    true
}

pub fn default_grid_size(screen_config: &window::ScreenConfig) -> f32 {
    match screen_config.screen_mode {
        window::ScreenMode::WINDOWED { width, height } => height * 0.8,
        window::ScreenMode::FULLSCREEN => screen_config.scr_size.height * 0.8,
    }
}

pub fn default_tile_size(screen_config: &window::ScreenConfig, num_rows : u32) -> f32 {
    match screen_config.screen_mode {
        window::ScreenMode::WINDOWED { width, height } => (height / num_rows as f32) * 0.8,
        window::ScreenMode::FULLSCREEN => (screen_config.scr_size.height / num_rows as f32) * 0.8,
    }
}
    