use crate::matrix::{Matrix, Renderer};

use super::StringBuilderConfig;
use super::renderer::StringMatrixRenderer;

pub struct StringMatrix<const WIDTH: usize, const HEIGHT: usize, const REGION_DEPTH: usize, COLOR> {
    pub(super) buffer: [[COLOR; WIDTH]; HEIGHT],
}

impl<
    const WIDTH: usize,
    const HEIGHT: usize,
    const REGION_DEPTH: usize,
    COLOR: Copy + Default + PartialEq,
> StringMatrix<WIDTH, HEIGHT, REGION_DEPTH, COLOR>
{
    pub fn new() -> Self {
        Self {
            buffer: [[COLOR::default(); WIDTH]; HEIGHT],
        }
    }

    pub fn width(&self) -> usize {
        WIDTH
    }

    pub fn height(&self) -> usize {
        HEIGHT
    }

    pub fn build_string(&self, config: &StringBuilderConfig) -> String {
        let mut output = String::with_capacity(WIDTH * (HEIGHT + 1));

        for row in &self.buffer {
            for pixel in row {
                if *pixel != COLOR::default() {
                    output.push_str(config.on);
                } else {
                    output.push_str(config.off);
                }
            }
            output.push_str("\r\n");
        }

        output
    }
}

impl<
    const WIDTH: usize,
    const HEIGHT: usize,
    const REGION_DEPTH: usize,
    COLOR: Copy + Default + PartialEq,
> Default for StringMatrix<WIDTH, HEIGHT, REGION_DEPTH, COLOR>
{
    fn default() -> Self {
        Self::new()
    }
}

impl<const WIDTH: usize, const HEIGHT: usize, const REGION_DEPTH: usize, COLOR: Copy + Default>
    Matrix<COLOR, REGION_DEPTH> for StringMatrix<WIDTH, HEIGHT, REGION_DEPTH, COLOR>
{
    fn render<F>(&mut self, clear_color: COLOR, render: F)
    where
        F: FnOnce(&mut dyn Renderer<COLOR, REGION_DEPTH>),
    {
        for row in &mut self.buffer {
            for pixel in row {
                *pixel = clear_color;
            }
        }

        let mut renderer = StringMatrixRenderer::new(self);
        render(&mut renderer);
    }
}
