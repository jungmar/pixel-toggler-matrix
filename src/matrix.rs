mod bitmap_view;
mod region;
mod renderer;

pub use bitmap_view::BitmapTilesView;
pub use region::{Region, RenderRegion};
pub use renderer::Renderer;

pub struct Matrix<const WIDTH: usize, const HEIGHT: usize, const REGION_DEPTH: usize, Color> {
    buffer: [[Color; WIDTH]; HEIGHT],
}

impl<const WIDTH: usize, const HEIGHT: usize, const REGION_DEPTH: usize, Color: Copy + Default>
    Default for Matrix<WIDTH, HEIGHT, REGION_DEPTH, Color>
{
    fn default() -> Self {
        Self {
            buffer: [[Color::default(); WIDTH]; HEIGHT],
        }
    }
}

impl<
    const WIDTH: usize,
    const HEIGHT: usize,
    const REGION_DEPTH: usize,
    Color: Copy + Default + PartialEq,
> Matrix<WIDTH, HEIGHT, REGION_DEPTH, Color>
{
    pub fn pixels(&self) -> &[[Color; WIDTH]; HEIGHT] {
        &self.buffer
    }

    pub fn render<F>(&mut self, clear_color: Color, f: F)
    where
        F: FnOnce(&mut Renderer<'_, WIDTH, HEIGHT, REGION_DEPTH, Color>),
    {
        for row in &mut self.buffer {
            row.fill(clear_color);
        }

        let mut renderer = Renderer::new(self);
        f(&mut renderer);
    }
}
