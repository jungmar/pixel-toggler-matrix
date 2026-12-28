use pixel_toggler_matrix::string_matrix::prelude::*;

fn main() {
    let mut matrix = StringMatrix::<8, 8, 4, bool>::new();

    // Define a smiley pattern with 5x5 pixels
    let smily = [
        [false, true ,  true,  true,  true, false],
        [true , false, false, false, false,  true],
        [true ,  true, false, false,  true,  true],
        [true , false, false, false, false,  true],
        [true , false, true, true, false,  true],
        [false, true , true ,  true,  true, false],
    ];
    let bitmap = BitmapView::from_rows(&smily);

    matrix.render(|renderer| {
        renderer.bitblt(-3, 2, bitmap);
    });

    print!("{}", matrix.build_string(&PRETTY_CONFIG));
}
