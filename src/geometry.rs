/// A pixel position; may lie outside the matrix, where drawing is clipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    /// Column, increasing to the right.
    pub x: isize,
    /// Row, increasing downwards.
    pub y: isize,
}

impl Point {
    /// Creates the point `(x, y)`.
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
    /// Top left corner.
    pub origin: Point,
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
}

impl Rect {
    /// Creates a rectangle of the given size with its top left corner at `origin`.
    pub fn new(origin: impl Into<Point>, width: usize, height: usize) -> Self {
        Self {
            origin: origin.into(),
            width,
            height,
        }
    }
}
