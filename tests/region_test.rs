use pixel_toggler_matrix::{Matrix, Rect, Style};

#[test]
fn region_begin_end() {
    let mut matrix = Matrix::<3, 3, bool>::default();

    matrix.render(false, |renderer| {
        renderer.region(Rect::new((1, 1), 1, 1), |renderer| {
            renderer.hline((0, 1), 3, true);
        });
    });

    assert_eq!(
        matrix.display(Style::SIMPLE).to_string(),
        "◯ ◯ ◯ \r\n◯ ● ◯ \r\n◯ ◯ ◯ \r\n"
    );
}

#[test]
fn region_is_restored_after_closure() {
    let mut matrix = Matrix::<3, 3, bool>::default();

    matrix.render(false, |renderer| {
        renderer.region(Rect::new((1, 1), 1, 1), |_| {});
        renderer.hline((0, 0), 3, true);
    });

    assert_eq!(
        matrix.display(Style::SIMPLE).to_string(),
        "● ● ● \r\n◯ ◯ ◯ \r\n◯ ◯ ◯ \r\n"
    );
}

#[test]
fn region_is_clipped_to_matrix() {
    let mut matrix = Matrix::<3, 3, bool>::default();

    matrix.render(false, |renderer| {
        renderer.region(Rect::new((-1, -1), usize::MAX, usize::MAX), |renderer| {
            for y in -1..=3 {
                renderer.hline((-5, y), usize::MAX, true);
            }
        });
    });

    assert_eq!(
        matrix.display(Style::SIMPLE).to_string(),
        "● ● ● \r\n● ● ● \r\n● ● ● \r\n"
    );
}

#[test]
fn nested_region_is_clipped_to_parent() {
    let mut matrix = Matrix::<3, 3, bool>::default();

    matrix.render(false, |renderer| {
        renderer.region(Rect::new((1, 1), 2, 2), |renderer| {
            renderer.region(Rect::new((0, 0), 2, 3), |renderer| {
                for y in 0..3 {
                    renderer.hline((0, y), 3, true);
                }
            });
        });
    });

    assert_eq!(
        matrix.display(Style::SIMPLE).to_string(),
        "◯ ◯ ◯ \r\n◯ ● ◯ \r\n◯ ● ◯ \r\n"
    );
}

#[test]
fn parent_region_is_restored_after_nested_region() {
    let mut matrix = Matrix::<3, 3, bool>::default();

    matrix.render(false, |renderer| {
        renderer.region(Rect::new((1, 1), 1, 1), |renderer| {
            renderer.region(Rect::new((0, 0), 0, 0), |_| {});
            renderer.hline((0, 1), 3, true);
        });
    });

    assert_eq!(
        matrix.display(Style::SIMPLE).to_string(),
        "◯ ◯ ◯ \r\n◯ ● ◯ \r\n◯ ◯ ◯ \r\n"
    );
}
