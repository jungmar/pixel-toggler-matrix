use pixel_toggler_matrix::{BitmapTilesView, Matrix, Style};

const X: bool = true;
const O: bool = false;

/// Endpoints `(x1, y1, x2, y2)` and the pixels the line is expected to set.
type LineCase<'a> = (isize, isize, isize, isize, &'a [(usize, usize)]);

#[test]
fn new_matrix_is_empty() {
    let matrix = Matrix::<8, 8, bool>::default();

    assert_eq!(matrix.width(), 8);
    assert_eq!(matrix.height(), 8);
    let empty_row = "◯ ◯ ◯ ◯ ◯ ◯ ◯ ◯ \r\n";
    assert_eq!(
        matrix.display(Style::SIMPLE).to_string(),
        empty_row.repeat(8)
    );
}

#[test]
fn displays_custom_style() {
    let mut matrix = Matrix::<2, 1, u8>::default();

    matrix.render(0, |renderer| {
        renderer.hline((1, 0), 1, 7);
    });

    let style = Style { on: "#", off: "." };
    assert_eq!(matrix.display(style).to_string(), ".#\r\n");
}

#[test]
fn draws_lines_in_both_directions() {
    let cases: &[LineCase] = &[
        (0, 0, 4, 2, &[(0, 0), (1, 0), (2, 1), (3, 1), (4, 2)]),
        (4, 2, 0, 0, &[(0, 0), (1, 0), (2, 1), (3, 1), (4, 2)]),
        (0, 4, 4, 2, &[(0, 4), (1, 4), (2, 3), (3, 3), (4, 2)]),
        (4, 2, 0, 4, &[(0, 4), (1, 4), (2, 3), (3, 3), (4, 2)]),
        (2, 4, 2, 1, &[(2, 1), (2, 2), (2, 3), (2, 4)]),
        (3, 3, 3, 3, &[(3, 3)]),
        (0, 0, 2, 4, &[(0, 0), (0, 1), (1, 2), (1, 3), (2, 4)]),
        (2, 4, 0, 0, &[(0, 0), (0, 1), (1, 2), (1, 3), (2, 4)]),
        (0, 4, 2, 0, &[(2, 0), (2, 1), (1, 2), (1, 3), (0, 4)]),
        (2, 0, 0, 4, &[(2, 0), (2, 1), (1, 2), (1, 3), (0, 4)]),
    ];

    for &(x1, y1, x2, y2, expected) in cases {
        let mut matrix = Matrix::<5, 5, bool>::default();
        matrix.render(false, |renderer| {
            renderer.line((x1, y1), (x2, y2), true);
        });

        for y in 0..5 {
            for x in 0..5 {
                assert_eq!(matrix.pixels()[y][x], expected.contains(&(x, y)));
            }
        }
    }
}

#[test]
fn draws_hline_blt() {
    let mut matrix = Matrix::<4, 4, bool>::default();

    matrix.render(false, |renderer| {
        renderer.hline_blt((1, 2), &[X, O, X, O]);
    });

    assert_eq!(
        matrix.display(Style::SIMPLE).to_string(),
        concat!(
            "◯ ◯ ◯ ◯ \r\n",
            "◯ ◯ ◯ ◯ \r\n",
            "◯ ● ◯ ● \r\n",
            "◯ ◯ ◯ ◯ \r\n"
        )
    );
}

#[test]
fn renders_hline() {
    let mut matrix = Matrix::<3, 2, bool>::default();

    matrix.render(false, |renderer| {
        renderer.hline((0, 1), 3, true);
    });

    assert_eq!(
        matrix.display(Style::SIMPLE).to_string(),
        "◯ ◯ ◯ \r\n● ● ● \r\n"
    );
}

#[test]
fn clips_drawing_at_matrix_edges() {
    let mut matrix = Matrix::<3, 2, bool>::default();

    matrix.render(false, |renderer| {
        renderer.hline((5, 0), 5, true);
        renderer.hline((-9, 0), 7, true);
        renderer.hline((0, 0), 0, true);
        renderer.hline_blt((3, 0), &[X, X]);
        renderer.hline_blt((-2, 0), &[X, X]);
    });
    assert_eq!(
        matrix.display(Style::SIMPLE).to_string(),
        "◯ ◯ ◯ \r\n◯ ◯ ◯ \r\n"
    );

    matrix.render(false, |renderer| {
        renderer.hline_blt((-1, 0), &[X, O, X, O, X]);
        renderer.line((1, 1), (7, 3), true);
    });
    assert_eq!(
        matrix.display(Style::SIMPLE).to_string(),
        "◯ ● ◯ \r\n◯ ● ● \r\n"
    );
}

#[test]
#[should_panic(expected = "bitmap must contain at least one tile")]
fn from_rows_rejects_zero_tiles() {
    BitmapTilesView::from_rows(0, &[[X]]);
}

#[test]
fn creates_filled_matrix_in_const_context() {
    const MATRIX: Matrix<2, 2, u8> = Matrix::new(7);

    assert_eq!(MATRIX.pixels(), &[[7, 7], [7, 7]]);
}

#[test]
fn bitblt_transparent_keeps_background() {
    let mut matrix = Matrix::<3, 2, u8>::default();
    let sprite = [[2, 0, 3], [0, 4, 0]];
    let bitmap = BitmapTilesView::from_rows(1, &sprite);

    matrix.render(1, |renderer| {
        renderer.bitblt_transparent((-1, 0), 0, bitmap, 0);
    });

    assert_eq!(matrix.pixels(), &[[1, 3, 1], [4, 1, 1]]);
}

#[test]
fn renders_bitmap_tiles() {
    let mut matrix = Matrix::<3, 3, bool>::default();

    // Define a smiley pattern with 6x6 pixels
    let smily = [[O, X, X, X, X, O], [X, O, X, X, O, X]];
    let bitmap = BitmapTilesView::from_rows(3, &smily);

    matrix.render(false, |renderer| {
        renderer.bitblt((1, 1), 0, bitmap);
    });

    assert_eq!(
        matrix.display(Style::SIMPLE).to_string(),
        "◯ ◯ ◯ \r\n◯ ◯ ● \r\n◯ ● ◯ \r\n"
    );

    matrix.render(false, |renderer| {
        renderer.bitblt((1, 1), 1, bitmap);
    });

    assert_eq!(
        matrix.display(Style::SIMPLE).to_string(),
        "◯ ◯ ◯ \r\n◯ ● ● \r\n◯ ● ● \r\n"
    );
}
