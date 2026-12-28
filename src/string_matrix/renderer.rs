use crate::matrix::{RenderRegion, Renderer};

use super::StringMatrix;

pub(super) struct StringMatrixRenderer<
    'a,
    const WIDTH: usize,
    const HEIGHT: usize,
    const REGION_DEPTH: usize,
    COLOR,
> {
    matrix: &'a mut StringMatrix<WIDTH, HEIGHT, REGION_DEPTH, COLOR>,
    region: RenderRegion<REGION_DEPTH>,
}

impl<'a, const WIDTH: usize, const HEIGHT: usize, const REGION_DEPTH: usize, COLOR>
    StringMatrixRenderer<'a, WIDTH, HEIGHT, REGION_DEPTH, COLOR>
{
    pub(super) fn new(matrix: &'a mut StringMatrix<WIDTH, HEIGHT, REGION_DEPTH, COLOR>) -> Self {
        Self {
            matrix,
            region: RenderRegion::new(WIDTH as isize, HEIGHT as isize),
        }
    }
}

impl<const WIDTH: usize, const HEIGHT: usize, const REGION_DEPTH: usize, COLOR: Copy + Default>
    Renderer<COLOR, REGION_DEPTH> for StringMatrixRenderer<'_, WIDTH, HEIGHT, REGION_DEPTH, COLOR>
{
    fn region(&self) -> &RenderRegion<REGION_DEPTH> {
        &self.region
    }

    fn hline(&mut self, x1: isize, x2: isize, y: isize, color: COLOR) {
        if self.region.is_visible_y(y) {
            let left = self.region.clamp_x(x1);
            let right = self.region.clamp_x(x2);
            for x in left..=right {
                self.matrix.buffer[y as usize][x as usize] = color;
            }
        }
    }

    fn hline_blt(&mut self, x: isize, y: isize, src: &[COLOR]) {
        if self.region.is_visible_y(y) {
            let left = self.region.clamp_x(x);
            let right = self.region.clamp_x(x + src.len() as isize);
            let src_offs = left - x;
            for (offset, color) in src.iter().enumerate().skip(src_offs as usize) {
                let target_x = left + offset as isize - src_offs;
                if target_x > right {
                    break;
                }
                self.matrix.buffer[y as usize][target_x as usize] = *color;
            }
        }
    }
}
