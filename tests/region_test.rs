use pixel_toggler_matrix::{Matrix, Style};

#[test]
fn region_begin_end() {
    let mut matrix = Matrix::<3, 3, bool>::default();

    matrix.render(false, |renderer| {
        renderer.region(1, 1, 2, 2, |renderer| {
            renderer.hline(0, 2, 1, true);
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
        renderer.region(1, 1, 2, 2, |_| {});
        renderer.hline(0, 2, 0, true);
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
        renderer.region(-1, -1, 10, 10, |renderer| {
            for y in -1..=3 {
                renderer.hline(-5, 10, y, true);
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
        renderer.region(1, 1, 3, 3, |renderer| {
            renderer.region(0, 0, 2, 3, |renderer| {
                for y in 0..3 {
                    renderer.hline(0, 2, y, true);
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
        renderer.region(1, 1, 2, 2, |renderer| {
            renderer.region(0, 0, 0, 0, |_| {});
            renderer.hline(0, 2, 1, true);
        });
    });

    assert_eq!(
        matrix.display(Style::SIMPLE).to_string(),
        "◯ ◯ ◯ \r\n◯ ● ◯ \r\n◯ ◯ ◯ \r\n"
    );
}
