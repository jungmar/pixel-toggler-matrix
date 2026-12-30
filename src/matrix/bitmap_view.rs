/// A view into a bitmap represented by a slice of pixels.
#[derive(Copy, Clone)]
pub struct BitmapTilesView<'a, COLOR> {
    pixels: &'a [COLOR],
    tiles: usize,  // number of tiles
    width: usize,  // width of a single tile in pixels
    height: usize, // height of a single tile in pixels
}

impl<'a, COLOR> BitmapTilesView<'a, COLOR> {
    pub fn new(pixels: &'a [COLOR], width: usize, height: usize, tiles: usize) -> Self {
        assert!(tiles > 0, "bitmap must contain at least one tile");
        assert_eq!(
            pixels.len(),
            (width * tiles)
                .checked_mul(height)
                .expect("bitmap dimensions overflowed"),
            "pixel count must equal width * tiles * height"
        );

        Self {
            pixels,
            tiles,
            width,
            height,
        }
    }

    pub fn from_rows<const WIDTH: usize, const HEIGHT: usize>(
        tiles: usize,
        rows: &'a [[COLOR; WIDTH]; HEIGHT],
    ) -> Self {
        assert_eq!(WIDTH % tiles, 0, "row width must divide evenly into tiles");
        Self::new(rows.as_flattened(), WIDTH / tiles, HEIGHT, tiles)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub(super) fn row(&self, tile: usize, y: usize) -> &'a [COLOR] {
        assert!(tile < self.tiles, "tile index out of bounds");
        assert!(y < self.height, "row index out of bounds");
        let start = y * self.width * self.tiles + tile * self.width;
        &self.pixels[start..start + self.width]
    }
}
