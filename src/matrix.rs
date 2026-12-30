mod bitmap_view;
mod region;
mod renderer;

pub use bitmap_view::BitmapTilesView;
pub use region::{Region, RenderRegion};
pub use renderer::Renderer;

pub struct Matrix<const WIDTH: usize, const HEIGHT: usize, const REGION_DEPTH: usize, COLOR> {
    buffer: [[COLOR; WIDTH]; HEIGHT],
}

impl<const WIDTH: usize, const HEIGHT: usize, const REGION_DEPTH: usize, COLOR: Copy + Default>
    Default for Matrix<WIDTH, HEIGHT, REGION_DEPTH, COLOR>
{
    fn default() -> Self {
        Self {
            buffer: [[COLOR::default(); WIDTH]; HEIGHT],
        }
    }
}

impl<
    const WIDTH: usize,
    const HEIGHT: usize,
    const REGION_DEPTH: usize,
    COLOR: Copy + Default + PartialEq,
> Matrix<WIDTH, HEIGHT, REGION_DEPTH, COLOR>
{
    pub fn pixels(&self) -> &[[COLOR; WIDTH]; HEIGHT] {
        &self.buffer
    }

    pub fn render<F>(&mut self, clear_color: COLOR, f: F)
    where
        F: FnOnce(&mut Renderer<'_, WIDTH, HEIGHT, REGION_DEPTH, COLOR>),
    {
        for row in &mut self.buffer {
            for pixel in row {
                *pixel = clear_color;
            }
        }

        let mut renderer = Renderer::new(self);
        f(&mut renderer);
    }
}
