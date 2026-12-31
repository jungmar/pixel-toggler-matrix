use super::{SIMPLE_CONFIG, StringMatrix};

/// Endpoints `(x1, y1, x2, y2)` and the pixels the line is expected to set.
type LineCase<'a> = (isize, isize, isize, isize, &'a [(usize, usize)]);

#[test]
fn init_matrix() {
    let matrix = StringMatrix::<8, 8, 4, bool>::new();

    assert_eq!(matrix.width(), 8);
    assert_eq!(matrix.height(), 8);
    let empty_row = "◯ ◯ ◯ ◯ ◯ ◯ ◯ ◯ \r\n";
    assert_eq!(matrix.build_string(&SIMPLE_CONFIG), empty_row.repeat(8));

    for y in 0..matrix.height() {
        for x in 0..matrix.width() {
            assert!(!matrix.pixels()[y][x]);
        }
    }
}

#[test]
fn draws_lines_in_both_directions() {
    let cases: &[LineCase] = &[
        (0, 0, 4, 2, &[(0, 0), (1, 0), (2, 1), (3, 1), (4, 2)]),
        (4, 2, 0, 0, &[(0, 0), (1, 0), (2, 1), (3, 1), (4, 2)]),
        (0, 4, 4, 2, &[(0, 4), (1, 4), (2, 3), (3, 3), (4, 2)]),
        (4, 2, 0, 4, &[(0, 4), (1, 4), (2, 3), (3, 3), (4, 2)]),
        (0, 0, 4, 2, &[(0, 0), (1, 0), (2, 1), (3, 1), (4, 2)]),
        (4, 2, 0, 0, &[(0, 0), (1, 0), (2, 1), (3, 1), (4, 2)]),
        (2, 4, 2, 1, &[(2, 1), (2, 2), (2, 3), (2, 4)]),
        (3, 3, 3, 3, &[(3, 3)]),
        (0, 0, 2, 4, &[(0, 0), (0, 1), (1, 2), (1, 3), (2, 4)]),
        (2, 4, 0, 0, &[(0, 0), (0, 1), (1, 2), (1, 3), (2, 4)]),
        (0, 4, 2, 0, &[(2, 0), (2, 1), (1, 2), (1, 3), (0, 4)]),
        (2, 0, 0, 4, &[(2, 0), (2, 1), (1, 2), (1, 3), (0, 4)]),
    ];

    for &(x1, y1, x2, y2, expected) in cases {
        let mut matrix = StringMatrix::<5, 5, 4, bool>::new();
        matrix.render(false, |renderer| {
            renderer.line(x1, y1, x2, y2, true);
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
    let mut matrix = StringMatrix::<4, 4, 2, bool>::new();
    let src = [true, false, true, false];

    matrix.render(false, |renderer| {
        renderer.hline_blt(1, 2, &src);
    });

    assert_eq!(
        matrix.build_string(&SIMPLE_CONFIG),
        concat!(
            "◯ ◯ ◯ ◯ \r\n",
            "◯ ◯ ◯ ◯ \r\n",
            "◯ ● ◯ ● \r\n",
            "◯ ◯ ◯ ◯ \r\n"
        )
    );
}

#[test]
fn render_clips_drawing_to_nested_region() {
    let mut matrix = StringMatrix::<4, 2, 4, bool>::new();

    matrix.render(false, |renderer| {
        renderer.hline(0, 3, 0, true);
    });

    assert_eq!(
        matrix.build_string(&SIMPLE_CONFIG),
        "● ● ● ● \r\n◯ ◯ ◯ ◯ \r\n"
    );
}
