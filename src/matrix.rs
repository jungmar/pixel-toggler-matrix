mod bitmap_view;
mod region;
mod renderer;

pub use bitmap_view::BitmapView;
pub use region::{Region, RenderRegion};
pub use renderer::Renderer;

pub trait Matrix<COLOR, const REGION_DEPTH: usize> {
    fn render<F>(&mut self, f: F)
    where
        F: FnOnce(&mut dyn Renderer<COLOR, REGION_DEPTH>);
}
