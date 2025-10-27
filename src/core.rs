use std::collections::HashSet;
use std::{default, rc};
use image::ImageFormat;
use macroquad::input::get_keys_pressed;
use macroquad::miniquad::KeyCode::G;
use macroquad::prelude::Image;
use macroquad::ui::KeyCode;
use crate::{NUM_COLUMNS, NUM_ROWS, DEFAULT_SPEED};
use crate::window::{Display, ScreenConfig};

pub trait Entity {
    fn spawn(x : f32, y:f32, grid: &Grid) -> Self where Self: Sized;

    fn delete(&self) -> ();

    fn default_dimensions(&self, grid: &Grid) -> Dimensions;

    fn initialize_params(&mut self, grid: &Grid);

    fn refresh_hitbox(&mut self) -> ();

    fn get_entity_png(&self) -> &Image;

    fn get_entity_default_dimensions(&self) -> &Dimensions;

    fn get_entity_coords(&self) -> &Coords;

    fn get_entity_coords_x(&self) -> &f32;

    fn get_entity_coords_y(&self) -> &f32;


}

pub trait Movable {

    fn moving(&mut self, grid: &Grid) -> bool;
    fn move_to(&mut self, direction: Move, grid: &Grid) -> ();

    fn get_direction(&self) -> &Move;
}

pub trait Item {

}

struct Layout<T> {
    snake_head_pos: (u32, u32), // (x, y)
    columns : u32,
    rows : u32,
    entities : Box<Vec<T>>
}

impl<T> Layout<T> {
    fn new(columns : u32, rows: u32) -> Self {
        Layout {
            snake_head_pos : (3,7),
            columns,
            rows,
            entities : Box::new(Vec::new())
        }

    }
}

#[derive(Debug,  Clone)]
pub struct Coords {
    x: f32,
    y: f32,
}

#[derive(Debug,  Clone)]
pub struct Range {
    start: f32,
    end: f32,
}

#[derive(Debug,  Clone)]
pub struct Dimensions {
    pub width: f32,
    pub height: f32,
}

#[derive(Debug,  Clone)]
pub struct Grid {
    position : Coords,
    dimensions : Dimensions,
    tile_size: f32,
    columns : u32,
    rows : u32,
}

impl Grid {
    pub fn new(screen_config: &ScreenConfig) -> Self {
        Grid {
            position: Coords {x:0.,y:0.},
            dimensions: Dimensions {width: super::utils::default_grid_size(screen_config), height:super::utils::default_grid_size(screen_config)},
            tile_size: super::utils::default_tile_size(screen_config, NUM_ROWS),
            columns: NUM_COLUMNS,
            rows: NUM_ROWS,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Snakehead {
    png: Image,
    coords: Coords, // (x, y)
    moving_to: Coords,
    pub direction : Move,
    speed : f32,
    hitbox_x : Range, // (left, right)
    hitbox_y : Range, // (top, down)
    dimensions : Dimensions, // (width, height)
}

impl Entity for Snakehead {
    fn spawn(x: f32, y : f32,  grid: &Grid) -> Self {
        Snakehead {
            coords: Coords {x : grid.tile_size * 5., y : (grid.tile_size * 5.) + 2. },
            moving_to: Coords {x : grid.tile_size * 5.,y : (grid.tile_size * 5.) + 2.},
            direction : Move::RIGHT,
            speed: 1.,
            dimensions : Dimensions { width:default::Default::default(), height: default::Default::default() },
            hitbox_x: Range {start: default::Default::default(), end : default::Default::default()},
            hitbox_y: Range {start: default::Default::default(), end : default::Default::default()},
            png: Image::from_file_with_format(include_bytes!("assets/snake_head.png"),Some(ImageFormat::Png)).unwrap(),
        }
    }

    fn delete(&self) -> () {

    }

    /**
    ** To resize png correctly
    **/
    fn default_dimensions(&self, grid: &Grid) -> Dimensions {
        let width = self.get_entity_png().width as f32; let height = self.get_entity_png().height as f32;

        if width > height {
            let scale = height / width;
            // Since width bigger, the width will be a little smaller than a tile, while the height will be proportionally sized down
            Dimensions { height : (grid.tile_size - 2.) * scale, width : grid.tile_size - 2. } // (height, width)
        }
        else {
            let scale = width / height;
            Dimensions { height : grid.tile_size - 2., width: (grid.tile_size - 2.) * scale } // (height, width)
        }
    }

    fn initialize_params(&mut self, grid: &Grid) -> () {
        self.dimensions = self.default_dimensions(grid);
        Self::refresh_hitbox(self);
    }

    /*
    ** Determine future direction
    ** If snake tries to turn around, keep going in straight line.
     */
    fn refresh_hitbox(&mut self) -> () {
        self.hitbox_x = Range { start : self.coords.x, end: self.coords.x + self.dimensions.width };
        self.hitbox_y = Range { start : self.coords.y, end : self.coords.y + self.dimensions.height };
    }

    fn get_entity_png(&self) -> &Image {
        &self.png
    }

    fn get_entity_default_dimensions(&self) -> &Dimensions {
        &self.dimensions
    }

    fn get_entity_coords(&self) -> &Coords {
        &self.coords
    }

    fn get_entity_coords_x(&self) -> &f32 {
        &self.coords.x
    }

    fn get_entity_coords_y(&self) -> &f32 {
        &self.coords.y
    }

}

impl Movable for Snakehead {
    /*
    ** Continue moving in chosen direction until destination is reached (reached new tile)
     */
    fn moving(&mut self, grid: &Grid) -> bool {
        let x = self.coords.x; let move_to_x = self.moving_to.x;
        let y = self.coords.y; let move_to_y = self.moving_to.y;

        match self.direction {
            Move::UP => {
                let new_move = y - (DEFAULT_SPEED * self.speed);
                // If new move brings us at or above next tile (move_to_y), stop at step (y = 0 is on top of window)
                if new_move <= move_to_y {
                    self.coords.y = move_to_y;
                    return false; // Destination reached. Don't continue moving
                }

                self.coords.y = new_move;
            },
            Move::DOWN => {
                let new_move = y + (DEFAULT_SPEED * self.speed);
                if new_move >= move_to_y {
                    self.coords.y = move_to_y;
                    return false; // Destination reached. Don't continue moving
                }

                self.coords.y = new_move;
            },
            Move::LEFT => {
                let new_move = x - (DEFAULT_SPEED * self.speed);
                if new_move <= move_to_x {
                    self.coords.x = move_to_x;
                    return false; // Destination reached. Don't continue moving
                }

                self.coords.x = new_move;
            },
            Move::RIGHT => {
                let new_move = x + (DEFAULT_SPEED * self.speed);
                if new_move >= move_to_x {
                    self.coords.x = move_to_x;
                    return false; // Destination reached. Don't continue moving
                }

                self.coords.x = new_move;
            },
        }
        true // Destination not reached. Continue moving
    }

    fn move_to(&mut self, direction: Move, grid: &Grid) -> () {
        match direction {
            Move::UP => {
                match &self.direction {
                    Move::DOWN => {self.moving_to.y += grid.tile_size;}, // If snake tries to go up but is going down, keep going down
                    _ => {
                        self.moving_to.y -= grid.tile_size;
                        self.direction = direction;
                    } // Otherwise move is valid : go up
                }
            },
            Move::RIGHT => {
                match &self.direction {
                    Move::LEFT => {self.moving_to.x -= grid.tile_size;},
                    _ => {
                        self.moving_to.x += grid.tile_size;
                        self.direction = direction;
                    }
                }

            },
            Move::DOWN => {
                match &self.direction {
                    Move::UP => {self.moving_to.y -= grid.tile_size;},
                    _ => {
                        self.moving_to.y += grid.tile_size;
                        self.direction = direction;
                    }
                }

            },
            Move::LEFT => {
                match &self.direction {
                    Move::RIGHT => {self.moving_to.x += grid.tile_size;},
                    _ => {
                        self.moving_to.x -= grid.tile_size;
                        self.direction = direction;
                    }
                }
            },
        }
        println!("Direction : {:?} and move_to : {:?}",self.direction, self.moving_to);
    }

    fn get_direction(&self) -> &Move {
        &self.direction
    }
}

impl Snakehead {

    /*
    ** Fetch last valid key pressed to determine next move
     */
    pub fn get_move(&self, mut controls: &mut Controls) -> Option<Move>{

        for key in controls.get_keys_buffer().iter().rev() {
            match key {
                crate::KeyCode::Left | crate::KeyCode::A | crate::KeyCode::Q  => {
                    return Some(Move::LEFT);
                },
                crate::KeyCode::Up | crate::KeyCode::Z | crate::KeyCode::W => {
                    return Some(Move::UP);
                },
                crate::KeyCode::Right | crate::KeyCode::D => {
                    return Some(Move::RIGHT);
                },
                crate::KeyCode::Down | crate::KeyCode::S => {
                    return Some(Move::DOWN);
                },
                _ => return None,
            }
        }
        None
    }
}

#[derive(Debug, Clone)]
pub enum Move {
    UP,
    DOWN,
    LEFT,
    RIGHT,
}

pub struct Controls {
    buffer : Vec<crate::KeyCode>
}

impl Controls {
    pub fn new() -> Controls {
        Controls { buffer: Vec::new() }
    }

    pub fn buffer_keys(&mut self) -> () {
        let mut keys_pressed : Vec<_> = get_keys_pressed().into_iter().collect();
        if keys_pressed.len() > 0 {
            self.buffer.append(&mut keys_pressed);
        }
    }

    pub fn get_keys_buffer(&mut self) -> Vec<crate::KeyCode> {
        let buffer = self.buffer.clone();
        self.buffer.clear();
        buffer
    }

}