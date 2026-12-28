#[derive(Copy, Clone)]

/// A view into a bitmap represented by a slice of pixels.
pub struct BitmapView<'a, COLOR> {
    pixels: &'a [COLOR],
    width: usize,
    height: usize,
}

impl<'a, COLOR> BitmapView<'a, COLOR> {
    pub fn new(pixels: &'a [COLOR], width: usize, height: usize) -> Self {
        assert_eq!(
            pixels.len(),
            width
                .checked_mul(height)
                .expect("bitmap dimensions overflowed"),
            "pixel count must equal width * height"
        );

        Self {
            pixels,
            width,
            height,
        }
    }

    pub fn from_rows<const WIDTH: usize, const HEIGHT: usize>(
        rows: &'a [[COLOR; WIDTH]; HEIGHT],
    ) -> Self {
        Self::new(rows.as_flattened(), WIDTH, HEIGHT)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub(super) fn row(&self, y: usize) -> &'a [COLOR] {
        let start = y * self.width;
        &self.pixels[start..start + self.width]
    }
}
