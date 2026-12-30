use pixel_toggler_matrix::string_matrix::prelude::*;

const X: bool = true;
const O : bool = false;

#[test]
fn renders_hline() {
    let mut matrix = StringMatrix::<3, 2, 4, bool>::new();

    matrix.render(false, |renderer| {
        renderer.hline(0, 2, 1, true);
    });

    assert_eq!(
        matrix.build_string(&SIMPLE_CONFIG), "◯ ◯ ◯ \r\n● ● ● \r\n"
    );
}

#[test]
fn clips_drawing_at_matrix_edges() {
    let mut matrix = StringMatrix::<3, 2, 1, bool>::new();

    matrix.render(false, |renderer| {
        renderer.hline(5, 9, 0, true);
        renderer.hline(-9, -3, 0, true);
        renderer.hline_blt(3, 0, &[X, X]);
        renderer.hline_blt(-2, 0, &[X, X]);
    });
    assert_eq!(
        matrix.build_string(&SIMPLE_CONFIG),
        "◯ ◯ ◯ \r\n◯ ◯ ◯ \r\n"
    );

    matrix.render(false, |renderer| {
        renderer.hline_blt(-1, 0, &[X, O, X, O, X]);
        renderer.line(1, 1, 7, 3, true);
    });
    assert_eq!(
        matrix.build_string(&SIMPLE_CONFIG),
        "◯ ● ◯ \r\n◯ ● ● \r\n"
    );
}

#[test]
fn renders_bitmap_tiles() {
    let mut matrix = StringMatrix::<3, 3, 2, bool>::new();

    // Define a smiley pattern with 6x6 pixels
    let smily = [
        [O,X, X,X, X,O],
        [X,O, X,X, O,X],
    ];
    let bitmap = BitmapTilesView::from_rows(3, &smily);

    matrix.render(false, |renderer| {
        renderer.bitblt(1, 1, 0, bitmap);
    });

    assert_eq!(
        matrix.build_string(&SIMPLE_CONFIG), "◯ ◯ ◯ \r\n◯ ◯ ● \r\n◯ ● ◯ \r\n"
    );

    matrix.render(false, |renderer| {
        renderer.bitblt(1, 1, 1, bitmap);
    });

    assert_eq!(
        matrix.build_string(&SIMPLE_CONFIG), "◯ ◯ ◯ \r\n◯ ● ● \r\n◯ ● ● \r\n"
    );
}
