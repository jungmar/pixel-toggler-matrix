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

    pub fn clamp_x(&self, x: isize) -> isize {
        x.clamp(
            self.stack[self.stack_pos].left,
            self.stack[self.stack_pos].right - 1,
        )
    }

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
