use core::ops::Range;

use crate::{BitmapTilesView, Matrix, Point, Rect};

/// Draws into a [`Matrix`], clipped to the current region.
///
/// Created by [`Matrix::render`].
pub struct Renderer<'a, const WIDTH: usize, const HEIGHT: usize, Color> {
    matrix: &'a mut Matrix<WIDTH, HEIGHT, Color>,
    clip: Region,
}

impl<'a, const WIDTH: usize, const HEIGHT: usize, Color: Copy> Renderer<'a, WIDTH, HEIGHT, Color> {
    pub(crate) fn new(matrix: &'a mut Matrix<WIDTH, HEIGHT, Color>) -> Self {
        Self {
            matrix,
            clip: Rect::new((0, 0), WIDTH, HEIGHT).into(),
        }
    }

    /// Draws with `f`, clipped to `area` within the current region.
    ///
    /// Coordinates inside `f` stay relative to the matrix, not to `area`.
    pub fn region<F>(&mut self, area: Rect, f: F)
    where
        F: FnOnce(&mut Renderer<'_, WIDTH, HEIGHT, Color>),
    {
        let clip = self.clip.intersect(area.into());
        f(&mut Renderer {
            matrix: &mut *self.matrix,
            clip,
        });
    }

    /// Draws a horizontal line of `len` pixels, starting at `start` going right.
    pub fn hline(&mut self, start: impl Into<Point>, len: usize, color: Color) {
        let Point { x, y } = start.into();
        if self.clip.is_visible_y(y)
            && let Some(span) = self.clip.clip_x(x, x.saturating_add_unsigned(len))
        {
            self.matrix.row_mut(y as usize)[span].fill(color);
        }
    }

    /// Copies the source colors into a row, starting at `start` going right.
    pub fn hline_blt(&mut self, start: impl Into<Point>, src: &[Color]) {
        if let Some((dst, src)) = self.clip_blt(start.into(), src) {
            dst.copy_from_slice(src);
        }
    }

    /// Returns the visible pixels of a row starting at `start`,
    /// together with the source colors belonging to them.
    fn clip_blt<'s>(
        &mut self,
        start: Point,
        src: &'s [Color],
    ) -> Option<(&mut [Color], &'s [Color])> {
        let Point { x, y } = start;
        if !self.clip.is_visible_y(y) {
            return None;
        }
        let span = self.clip.clip_x(x, x.saturating_add_unsigned(src.len()))?;
        let src_start = (span.start as isize - x) as usize;
        let src = &src[src_start..src_start + span.len()];
        Some((&mut self.matrix.row_mut(y as usize)[span], src))
    }

    /// Draws a line between `from` and `to`, including both points.
    pub fn line(&mut self, from: impl Into<Point>, to: impl Into<Point>, color: Color) {
        let Point {
            x: mut x1,
            y: mut y1,
        } = from.into();
        let Point {
            x: mut x2,
            y: mut y2,
        } = to.into();

        // Bresenham steps along the longer axis, so transpose steep lines.
        let steep = y2.abs_diff(y1) > x2.abs_diff(x1);
        if steep {
            core::mem::swap(&mut x1, &mut y1);
            core::mem::swap(&mut x2, &mut y2);
        }
        if x1 > x2 {
            core::mem::swap(&mut x1, &mut x2);
            core::mem::swap(&mut y1, &mut y2);
        }

        // Horizontal lines can be filled in one go.
        if y1 == y2 && !steep {
            self.hline((x1, y1), x2.abs_diff(x1).saturating_add(1), color);
            return;
        }

        let dx = x2 - x1;
        let dy = (y2 - y1).abs();
        let y_step = (y2 - y1).signum();
        let mut y = y1;
        let mut d = 2 * dy - dx;

        for x in x1..=x2 {
            let pixel = if steep { (y, x) } else { (x, y) };
            self.hline(pixel, 1, color);
            if d > 0 {
                y += y_step;
                d -= 2 * dx;
            }
            d += 2 * dy;
        }
    }

    /// Copies a bitmap tile with its top left corner at `pos`.
    ///
    /// # Panics
    ///
    /// Panics if `tile` is out of bounds.
    pub fn bitblt(&mut self, pos: impl Into<Point>, tile: usize, src: BitmapTilesView<'_, Color>) {
        let Point { x, y } = pos.into();
        for row in 0..src.height() {
            self.hline_blt((x, y + row as isize), src.row(tile, row));
        }
    }

    /// Like [`Renderer::bitblt`], but skips source pixels of the color
    /// `transparent`, so the background stays visible there.
    ///
    /// # Panics
    ///
    /// Panics if `tile` is out of bounds.
    pub fn bitblt_transparent(
        &mut self,
        pos: impl Into<Point>,
        tile: usize,
        src: BitmapTilesView<'_, Color>,
        transparent: Color,
    ) where
        Color: PartialEq,
    {
        let Point { x, y } = pos.into();
        for row in 0..src.height() {
            let start = Point::new(x, y + row as isize);
            if let Some((dst, src)) = self.clip_blt(start, src.row(tile, row)) {
                for (dst, &src) in dst.iter_mut().zip(src) {
                    if src != transparent {
                        *dst = src;
                    }
                }
            }
        }
    }
}

/// A clipping rectangle stored as edges; `right` and `bottom` are exclusive.
#[derive(Copy, Clone)]
struct Region {
    left: isize,
    top: isize,
    right: isize,
    bottom: isize,
}

impl From<Rect> for Region {
    fn from(rect: Rect) -> Self {
        Self {
            left: rect.origin.x,
            top: rect.origin.y,
            right: rect.origin.x.saturating_add_unsigned(rect.width),
            bottom: rect.origin.y.saturating_add_unsigned(rect.height),
        }
    }
}

impl Region {
    fn intersect(self, other: Self) -> Self {
        Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        }
    }

    fn is_visible_y(&self, y: isize) -> bool {
        y >= self.top && y < self.bottom
    }

    /// Returns the visible part of the half-open span `start..end`,
    /// or `None` if the span is empty or lies completely outside the region.
    fn clip_x(&self, start: isize, end: isize) -> Option<Range<usize>> {
        let start = start.max(self.left);
        let end = end.min(self.right);
        (start < end).then_some(start as usize..end as usize)
    }
}
