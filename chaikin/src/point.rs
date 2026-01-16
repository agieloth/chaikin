/// Structure représentant un point 2D dans l'espace
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    /// Crée un nouveau point avec les coordonnées données
    pub fn new(x: f32, y: f32) -> Self {
        Point { x, y }
    }
}