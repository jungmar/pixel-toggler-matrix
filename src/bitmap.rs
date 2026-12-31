/// A view into a bitmap represented by a slice of pixels.
///
/// The tiles lie side by side, so each pixel row contains one row of every tile.
#[derive(Copy, Clone)]
pub struct BitmapTilesView<'a, Color> {
    pixels: &'a [Color],
    tiles: usize,  // number of tiles
    width: usize,  // width of a single tile in pixels
    height: usize, // height of a single tile in pixels
}

impl<'a, Color> BitmapTilesView<'a, Color> {
    /// Creates a view of `tiles` tiles, each `width` x `height` pixels.
    ///
    /// # Panics
    ///
    /// Panics if `tiles` is 0 or `pixels.len()` is not `width * tiles * height`.
    pub fn new(pixels: &'a [Color], width: usize, height: usize, tiles: usize) -> Self {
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

    /// Creates a view of a 2D array, split horizontally into `tiles` tiles.
    ///
    /// # Panics
    ///
    /// Panics if `tiles` is 0 or `WIDTH` is not a multiple of `tiles`.
    pub fn from_rows<const WIDTH: usize, const HEIGHT: usize>(
        tiles: usize,
        rows: &'a [[Color; WIDTH]; HEIGHT],
    ) -> Self {
        assert!(tiles > 0, "bitmap must contain at least one tile");
        assert_eq!(WIDTH % tiles, 0, "row width must divide evenly into tiles");
        Self::new(rows.as_flattened(), WIDTH / tiles, HEIGHT, tiles)
    }

    /// Width of a single tile in pixels.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Height of a single tile in pixels.
    pub fn height(&self) -> usize {
        self.height
    }

    pub(crate) fn row(&self, tile: usize, y: usize) -> &'a [Color] {
        assert!(tile < self.tiles, "tile index out of bounds");
        assert!(y < self.height, "row index out of bounds");
        let start = y * self.width * self.tiles + tile * self.width;
        &self.pixels[start..start + self.width]
    }
}
