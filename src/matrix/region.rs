use core::ops::Range;

/// A clipping rectangle; `right` and `bottom` are exclusive.
#[derive(Copy, Clone)]
pub(super) struct Region {
    left: isize,
    top: isize,
    right: isize,
    bottom: isize,
}

impl Region {
    pub(super) fn new(left: isize, top: isize, right: isize, bottom: isize) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub(super) fn intersect(self, other: Self) -> Self {
        Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        }
    }

    pub(super) fn is_visible_y(&self, y: isize) -> bool {
        y >= self.top && y < self.bottom
    }

    /// Returns the visible part of the half-open span `start..end`,
    /// or `None` if the span is empty or lies completely outside the region.
    pub(super) fn clip_x(&self, start: isize, end: isize) -> Option<Range<usize>> {
        let start = start.max(self.left);
        let end = end.min(self.right);
        (start < end).then_some(start as usize..end as usize)
    }
}
