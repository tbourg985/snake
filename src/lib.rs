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