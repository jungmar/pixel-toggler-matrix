use super::{BitmapTilesView, Matrix, RenderRegion};

pub struct Renderer<'a, const WIDTH: usize, const HEIGHT: usize, const REGION_DEPTH: usize, COLOR> {
    matrix: &'a mut Matrix<WIDTH, HEIGHT, REGION_DEPTH, COLOR>,
    region: RenderRegion<REGION_DEPTH>,
}

impl<'a, const WIDTH: usize, const HEIGHT: usize, const REGION_DEPTH: usize, COLOR: Copy>
    Renderer<'a, WIDTH, HEIGHT, REGION_DEPTH, COLOR>
{
    pub fn new(matrix: &'a mut Matrix<WIDTH, HEIGHT, REGION_DEPTH, COLOR>) -> Self {
        Self {
            matrix,
            region: RenderRegion::new(WIDTH as isize, HEIGHT as isize),
        }
    }

    /// Returns the current render region.
    pub fn region(&self) -> &RenderRegion<REGION_DEPTH> {
        &self.region
    }

    /// Draws a horizontal line from (x1, y) to (x2, y) with the given color.
    pub fn hline(&mut self, x1: isize, x2: isize, y: isize, color: COLOR) {
        if self.region.is_visible_y(y) {
            let left = self.region.clamp_x(x1);
            let right = self.region.clamp_x(x2);
            for x in left..=right {
                self.matrix.buffer[y as usize][x as usize] = color;
            }
        }
    }

    /// Draws a horizontal line from (x, y) with the given source colors.
    pub fn hline_blt(&mut self, x: isize, y: isize, src: &[COLOR]) {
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

    /// Draws a line from (x1, y1) to (x2, y2) with the given color.
    pub fn line(&mut self, mut x1: isize, mut y1: isize, mut x2: isize, mut y2: isize, color: COLOR)
    where
        COLOR: Copy,
    {
        if x1 > x2 {
            std::mem::swap(&mut x1, &mut x2);
            std::mem::swap(&mut y1, &mut y2);
        }

        let dx = x2 - x1;
        let dy = y2 - y1;

        if dx == 0 {
            if y1 > y2 {
                std::mem::swap(&mut y1, &mut y2);
            }
            for y in y1..=y2 {
                self.hline(x1, x1, y, color);
            }
        } else if dy == 0 {
            self.hline(x1, x2, y1, color);
        } else if dy >= 0 {
            self.hline(x1, x1, y1, color);
            let mut y = y1;
            let mut d = 2 * dy - dx;
            let d0 = 2 * dy;
            let dn0 = 2 * (dy - dx);

            for x in x1 + 1..=x2 {
                if d <= 0 {
                    d += d0;
                } else {
                    d += dn0;
                    y += 1;
                }
                self.hline(x, x, y, color);
            }
        } else {
            self.hline(x1, x1, y1, color);
            let mut y = y1;
            let mut d = 2 * dy + dx;
            let d0 = 2 * dy;
            let dn0 = 2 * (dy + dx);

            for x in x1 + 1..=x2 {
                if d >= 0 {
                    d += d0;
                } else {
                    d += dn0;
                    y -= 1;
                }
                self.hline(x, x, y, color);
            }
        }
    }

    pub fn bitblt(&mut self, x: isize, y: isize, tile: usize, src: BitmapTilesView<'_, COLOR>) {
        for row in 0..src.height() {
            self.hline_blt(x, y + row as isize, src.row(tile, row));
        }
    }
}
