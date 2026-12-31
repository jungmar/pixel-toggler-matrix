/// A pixel position; may lie outside the matrix, where drawing is clipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

impl Point {
    pub const fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }
}

impl From<(isize, isize)> for Point {
    fn from((x, y): (isize, isize)) -> Self {
        Self::new(x, y)
    }
}

/// A rectangle given by its top left corner and its size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub origin: Point,
    pub width: usize,
    pub height: usize,
}

impl Rect {
    pub fn new(origin: impl Into<Point>, width: usize, height: usize) -> Self {
        Self {
            origin: origin.into(),
            width,
            height,
        }
    }
}
