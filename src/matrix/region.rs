use std::ops::Range;

#[derive(Copy, Clone)]
pub struct Region {
    left: isize,
    top: isize,
    right: isize,
    bottom: isize,
}

pub struct RenderRegion<const DEPTH: usize> {
    stack: [Region; DEPTH],
    stack_pos: usize,
}

impl<const DEPTH: usize> RenderRegion<DEPTH> {
    pub fn new(width: isize, height: isize) -> Self {
        assert!(DEPTH > 0, "RenderRegion requires a nonzero stack depth");

        let mut ctx = Self {
            stack: [Region {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            }; DEPTH],
            stack_pos: 0,
        };
        ctx.stack[0] = Region {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        ctx
    }

    pub fn is_visible_y(&self, y: isize) -> bool {
        y >= self.stack[self.stack_pos].top && y < self.stack[self.stack_pos].bottom
    }

    /// Returns the visible part of the half-open span `start..end`,
    /// or `None` if the span is empty or lies completely outside the region.
    pub fn clip_x(&self, start: isize, end: isize) -> Option<Range<usize>> {
        let start = start.max(self.stack[self.stack_pos].left);
        let end = end.min(self.stack[self.stack_pos].right);
        (start < end).then_some(start as usize..end as usize)
    }
}

#[expect(dead_code, reason = "nested regions are not exposed yet")]
impl<const DEPTH: usize> RenderRegion<DEPTH> {
    fn width(&self) -> isize {
        let attr = self.stack[self.stack_pos];
        attr.right - attr.left
    }

    fn height(&self) -> isize {
        let attr = self.stack[self.stack_pos];
        attr.bottom - attr.top
    }

    fn is_clipped(&self, x: isize, y: isize) -> bool {
        let attr = self.stack[self.stack_pos];
        x < attr.left || y < attr.top || x >= attr.right || y >= attr.bottom
    }

    fn begin_region(&mut self, left: isize, top: isize, right: isize, bottom: isize) {
        if self.stack_pos + 1 < DEPTH {
            self.stack_pos += 1;
            self.stack[self.stack_pos] = Region {
                left,
                top,
                right,
                bottom,
            };
        }
    }

    fn end_region(&mut self) {
        if self.stack_pos > 0 {
            self.stack_pos -= 1;
        }
    }
}
