use super::{BitmapTilesView, Matrix, RenderRegion};

pub struct Renderer<'a, const WIDTH: usize, const HEIGHT: usize, const REGION_DEPTH: usize, Color> {
    matrix: &'a mut Matrix<WIDTH, HEIGHT, REGION_DEPTH, Color>,
    region: RenderRegion<REGION_DEPTH>,
}

impl<'a, const WIDTH: usize, const HEIGHT: usize, const REGION_DEPTH: usize, Color: Copy>
    Renderer<'a, WIDTH, HEIGHT, REGION_DEPTH, Color>
{
    pub fn new(matrix: &'a mut Matrix<WIDTH, HEIGHT, REGION_DEPTH, Color>) -> Self {
        Self {
            matrix,
            region: RenderRegion::new(WIDTH as isize, HEIGHT as isize),
        }
    }

    /// Draws with `f`, clipped to the given region within the current one.
    /// `f` is not called if the region stack is full.
    pub fn region<F>(&mut self, left: isize, top: isize, right: isize, bottom: isize, f: F)
    where
        F: FnOnce(&mut Renderer<'_, WIDTH, HEIGHT, REGION_DEPTH, Color>),
    {
        if self.region.begin(left, top, right, bottom) {
            f(self);
            self.region.end();
        }
    }

    /// Draws a horizontal line from (x1, y) to (x2, y) with the given color.
    pub fn hline(&mut self, x1: isize, x2: isize, y: isize, color: Color) {
        if self.region.is_visible_y(y)
            && let Some(span) = self.region.clip_x(x1, x2.saturating_add(1))
        {
            self.matrix.buffer[y as usize][span].fill(color);
        }
    }

    /// Draws a horizontal line from (x, y) with the given source colors.
    pub fn hline_blt(&mut self, x: isize, y: isize, src: &[Color]) {
        let end = x.saturating_add(src.len() as isize);
        if self.region.is_visible_y(y)
            && let Some(span) = self.region.clip_x(x, end)
        {
            let src_start = (span.start as isize - x) as usize;
            let src = &src[src_start..src_start + span.len()];
            self.matrix.buffer[y as usize][span].copy_from_slice(src);
        }
    }

    /// Draws a line from (x1, y1) to (x2, y2) with the given color.
    pub fn line(&mut self, mut x1: isize, mut y1: isize, mut x2: isize, mut y2: isize, color: Color)
    where
        Color: Copy,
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

    pub fn bitblt(&mut self, x: isize, y: isize, tile: usize, src: BitmapTilesView<'_, Color>) {
        for row in 0..src.height() {
            self.hline_blt(x, y + row as isize, src.row(tile, row));
        }
    }
}
