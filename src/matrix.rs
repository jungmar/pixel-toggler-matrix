use crate::Renderer;

/// A pixel buffer of `WIDTH` x `HEIGHT` pixels.
///
/// Create it with [`Matrix::new`], or with [`Matrix::default`] to fill it
/// with `Color::default()`.
#[derive(Clone, Debug)]
pub struct Matrix<const WIDTH: usize, const HEIGHT: usize, Color> {
    buffer: [[Color; WIDTH]; HEIGHT],
}

impl<const WIDTH: usize, const HEIGHT: usize, Color: Copy + Default> Default
    for Matrix<WIDTH, HEIGHT, Color>
{
    fn default() -> Self {
        Self::new(Color::default())
    }
}

impl<const WIDTH: usize, const HEIGHT: usize, Color> Matrix<WIDTH, HEIGHT, Color> {
    /// Width in pixels.
    pub fn width(&self) -> usize {
        WIDTH
    }

    /// Height in pixels.
    pub fn height(&self) -> usize {
        HEIGHT
    }

    /// The pixels as rows from top to bottom, e.g. to send them to a display.
    pub fn pixels(&self) -> &[[Color; WIDTH]; HEIGHT] {
        &self.buffer
    }

    pub(crate) fn row_mut(&mut self, y: usize) -> &mut [Color; WIDTH] {
        &mut self.buffer[y]
    }
}

impl<const WIDTH: usize, const HEIGHT: usize, Color: Copy> Matrix<WIDTH, HEIGHT, Color> {
    /// Creates a matrix filled with `fill`, also usable in a `static`.
    pub const fn new(fill: Color) -> Self {
        Self {
            buffer: [[fill; WIDTH]; HEIGHT],
        }
    }

    /// Fills the matrix with `clear_color` and then draws with `f`.
    pub fn render<F>(&mut self, clear_color: Color, f: F)
    where
        F: FnOnce(&mut Renderer<'_, WIDTH, HEIGHT, Color>),
    {
        for row in &mut self.buffer {
            row.fill(clear_color);
        }

        let mut renderer = Renderer::new(self);
        f(&mut renderer);
    }
}
