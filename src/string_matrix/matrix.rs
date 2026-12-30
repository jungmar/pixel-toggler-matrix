use crate::matrix::{Matrix, Renderer};

use super::StringBuilderConfig;

pub struct StringMatrix<const WIDTH: usize, const HEIGHT: usize, const REGION_DEPTH: usize, COLOR> {
    matrix: Matrix<WIDTH, HEIGHT, REGION_DEPTH, COLOR>,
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
            matrix: Matrix::default(),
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

        for row in self.matrix.pixels() {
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

    pub fn render<F>(&mut self, clear_color: COLOR, render: F)
    where
        F: FnOnce(&mut Renderer<'_, WIDTH, HEIGHT, REGION_DEPTH, COLOR>),
    {
        self.matrix.render(clear_color, render);
    }

    #[cfg(test)]
    pub(super) fn pixels(&self) -> &[[COLOR; WIDTH]; HEIGHT] {
        self.matrix.pixels()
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
