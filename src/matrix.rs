mod bitmap_view;
mod region;
mod renderer;

pub use bitmap_view::BitmapTilesView;
pub use region::{Region, RenderRegion};
pub use renderer::Renderer;

pub trait Matrix<COLOR, const REGION_DEPTH: usize> {
    fn render<F>( &mut self, clear_color: COLOR, f: F)
    where
        F: FnOnce(&mut dyn Renderer<COLOR, REGION_DEPTH>);
}
