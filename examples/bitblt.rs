use pixel_toggler_matrix::string_matrix::prelude::*;

const O: bool = true;
const I : bool = false;

fn main() {
    let mut matrix = StringMatrix::<8, 8, 4, bool>::new();

    // Define a smiley pattern with 6x6 pixels
    let smily = [
        [I,O,O,O,O,I],
        [O,I,I,I,I,O],
        [O,O,I,I,O,O],
        [O,I,I,I,I,O],
        [O,I,O,O,I,O],
        [I,O,O,O,O,I],
    ];
    let bitmap = BitmapView::from_rows(&smily);

    matrix.render(|renderer| {
        renderer.bitblt(1, 1, bitmap);
    });

    print!("{}", matrix.build_string(&PRETTY_CONFIG));
}
