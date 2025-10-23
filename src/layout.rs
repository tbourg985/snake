struct Layout {
    snake_head_pos: (u32, u32), // (x, y)
    columns : u32,
    rows : u32,
    apple_pos : Option<u32>
}

impl Layout {
    fn new(columns : u32, rows: u32) -> Self {
        Layout {
            snake_head_pos : (3,7),
            columns,
            rows,
            apple_pos : None
        }

    }
}