mod bitmap_view;
mod region;
mod renderer;

pub use bitmap_view::BitmapTilesView;
pub use renderer::Renderer;

pub struct Matrix<const WIDTH: usize, const HEIGHT: usize, Color> {
    buffer: [[Color; WIDTH]; HEIGHT],
}

impl<const WIDTH: usize, const HEIGHT: usize, Color: Copy + Default> Default
    for Matrix<WIDTH, HEIGHT, Color>
{
    fn default() -> Self {
        Self {
            buffer: [[Color::default(); WIDTH]; HEIGHT],
        }
    }
}

impl<const WIDTH: usize, const HEIGHT: usize, Color> Matrix<WIDTH, HEIGHT, Color> {
    pub fn width(&self) -> usize {
        WIDTH
    }

    pub fn height(&self) -> usize {
        HEIGHT
    }

    pub fn pixels(&self) -> &[[Color; WIDTH]; HEIGHT] {
        &self.buffer
    }
}

impl<const WIDTH: usize, const HEIGHT: usize, Color: Copy> Matrix<WIDTH, HEIGHT, Color> {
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
