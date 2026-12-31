use crate::matrix::{Matrix, Renderer};

use super::StringBuilderConfig;

pub struct StringMatrix<const WIDTH: usize, const HEIGHT: usize, Color> {
    matrix: Matrix<WIDTH, HEIGHT, Color>,
}

impl<const WIDTH: usize, const HEIGHT: usize, Color: Copy + Default + PartialEq>
    StringMatrix<WIDTH, HEIGHT, Color>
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
                if *pixel != Color::default() {
                    output.push_str(config.on);
                } else {
                    output.push_str(config.off);
                }
            }
            output.push_str("\r\n");
        }

        output
    }

    pub fn render<F>(&mut self, clear_color: Color, render: F)
    where
        F: FnOnce(&mut Renderer<'_, WIDTH, HEIGHT, Color>),
    {
        self.matrix.render(clear_color, render);
    }

    #[cfg(test)]
    pub(super) fn pixels(&self) -> &[[Color; WIDTH]; HEIGHT] {
        self.matrix.pixels()
    }
}

impl<const WIDTH: usize, const HEIGHT: usize, Color: Copy + Default + PartialEq> Default
    for StringMatrix<WIDTH, HEIGHT, Color>
{
    fn default() -> Self {
        Self::new()
    }
}
